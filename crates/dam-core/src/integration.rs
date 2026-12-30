//! Integration frontier (v2.1.0).

use crate::wall3d::{wall3d, Wall3dParams};
use crate::{DamType, Params};

fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}

// 1. Live coupling assessment: wall state -> health delta.
#[derive(Clone, Debug, Default)]
pub struct LiveResult {
    pub crown_mm: f64, pub damage: f64, pub health_delta: f64,
    pub solve_ms_estimate: f64,
}
pub fn live_wall(p: &Params, w: &Wall3dParams) -> LiveResult {
    let r = wall3d(p, &coarse(w));
    LiveResult {
        crown_mm: r.crown_disp_mm, damage: r.max_damage,
        health_delta: -(r.max_damage * 0.02
            + (r.crown_disp_mm.abs() / 500.0).min(0.01)),
        solve_ms_estimate: r.cg_iterations as f64 * 0.35,
    }
}

// 2. Graded mesh + Richardson.
#[derive(Clone, Debug, Default)]
pub struct GradedResult {
    pub crown_uniform: f64, pub crown_graded: f64,
    pub vm_uniform: f64, pub vm_graded: f64,
    pub extrapolated: f64, pub error_pct: f64, pub grade: f64,
}
pub fn graded_mesh(p: &Params, w: &Wall3dParams) -> GradedResult {
    let mut crowns = [0.0; 3];
    let mut uni = (0.0, 0.0);
    let mut grd = (0.0, 0.0);
    for (k, d) in [1usize, 2, 3].iter().enumerate() {
        let mut cur = coarse(w);
        cur.density = *d;
        cur.graded_mesh = true;
        let r = wall3d(p, &cur);
        crowns[k] = r.crown_disp_mm;
        if *d == 2 { grd = (r.crown_disp_mm, r.max_vm_mpa); }
    }
    let mut cur = coarse(w);
    cur.density = 2;
    let r = wall3d(p, &cur);
    uni = (r.crown_disp_mm, r.max_vm_mpa);
    let extrap = crowns[2] + (crowns[2] - crowns[1]) / 0.8;
    let err = (extrap - crowns[2]).abs()
        / extrap.abs().max(1.0) * 100.0;
    GradedResult {
        crown_uniform: uni.0, crown_graded: grd.0,
        vm_uniform: uni.1, vm_graded: grd.1,
        extrapolated: extrap, error_pct: err,
        grade: if err < 2.0 { 3.0 } else if err < 6.0 { 2.0 }
            else { 1.0 },
    }
}

// 3. Preconditioner comparison incl deflation.
#[derive(Clone, Debug, Default)]
pub struct PrecondResult {
    pub jacobi: f64, pub block: f64, pub deflation: f64,
    pub reduction_pct: f64,
}
pub fn precond(p: &Params, w: &Wall3dParams) -> PrecondResult {
    let mut iters = [0.0; 3];
    for pc in 0..3 {
        let mut cur = coarse(w);
        cur.density = 2;
        cur.solver_pc = pc;
        iters[pc] = wall3d(p, &cur).cg_iterations as f64;
    }
    PrecondResult {
        jacobi: iters[0], block: iters[1], deflation: iters[2],
        reduction_pct: (1.0 - iters[2] / iters[0].max(1.0)) * 100.0,
    }
}

// 4. Hoover pendulum seasonal fit vs published band.
#[derive(Clone, Debug, Default)]
pub struct PendulumResult {
    pub model_range_mm: f64, pub published_range_mm: f64,
    pub ratio: f64, pub fitted_thermal_scale: f64,
    pub series: Vec<[f64; 2]>,
}
pub fn pendulum(w: &Wall3dParams) -> PendulumResult {
    let mut hoover = Params::default();
    hoover.dam_type = DamType::ArchGravity;
    hoover.height_m = 221.0;
    hoover.crest_len_m = 379.0;
    hoover.base_width_m = 200.0;
    hoover.crest_width_m = 14.0;
    hoover.arch_radius_m = 241.0;
    hoover.arch_angle_deg = 115.0;
    let mut crowns = Vec::new();
    let mut series = Vec::new();
    for m in 0..12 {
        let phase = m as f64 / 12.0;
        let mut cur = coarse(w);
        cur.fault_on = false;
        cur.thermal_delta_c = 16.0 * (6.283185307 * phase).sin();
        cur.water_frac = 0.82
            + 0.10 * (6.283185307 * phase + 1.2).sin();
        let r = wall3d(&hoover, &cur);
        crowns.push(r.crown_disp_mm);
        series.push([m as f64, r.crown_disp_mm]);
    }
    let range = crowns.iter().cloned().fold(f64::MIN, f64::max)
        - crowns.iter().cloned().fold(f64::MAX, f64::min);
    // Published seasonal crest movement order +/-10-15 mm
    // (range ~20-30 mm); weak secondary sources, screening.
    let published = 25.0;
    PendulumResult {
        model_range_mm: range, published_range_mm: published,
        ratio: range / published,
        fitted_thermal_scale: published / range.max(1.0),
        series,
    }
}

// 5. Transient THM PDE through thickness.
#[derive(Clone, Debug, Default)]
pub struct ThmPdeResult {
    pub penetration_m: f64, pub core_temp_c: f64,
    pub surface_temp_c: f64, pub pore_front_m: f64,
    pub thermal_stress_mpa: f64, pub series: Vec<[f64; 3]>,
}
pub fn thm_pde(p: &Params, w: &Wall3dParams) -> ThmPdeResult {
    let thick = (p.base_width_m * 0.55).max(8.0);
    let n = 24usize;
    let dx = thick / (n - 1) as f64;
    let alpha = 3.0e-6; // m2/s concrete diffusivity approx
    let dt = 86400.0;
    let mut temp = vec![12.0f64; n];
    let mut pore = vec![0.0f64; n];
    let head = w.water_frac.clamp(0.0, 1.05) * p.height_m;
    let mut series = Vec::new();
    for day in 0..365 {
        let surf = 12.0 + 14.0
            * (6.283185307 * day as f64 / 365.0).sin();
        let mut next = temp.clone();
        next[0] = 10.0; // upstream water temp
        next[n - 1] = surf;
        for i in 1..n - 1 {
            next[i] = temp[i] + alpha * dt / (dx * dx)
                * (temp[i-1] - 2.0 * temp[i] + temp[i+1]);
        }
        temp = next;
        let mut pn = pore.clone();
        pn[0] = head;
        for i in 1..n - 1 {
            pn[i] = pore[i] + 2.0e-7 * dt / (dx * dx)
                * (pore[i-1] - 2.0 * pore[i] + pore[i+1]);
        }
        pore = pn;
        if day % 30 == 0 {
            series.push([day as f64, temp[n/2], pore[n/2]]);
        }
    }
    let pen = (alpha * 365.0 * 86400.0).sqrt();
    let front = (0..n).rev()
        .find(|&i| pore[i] > 0.05 * head)
        .map(|i| i as f64 * dx).unwrap_or(0.0);
    ThmPdeResult {
        penetration_m: pen, core_temp_c: temp[n/2],
        surface_temp_c: temp[n-1], pore_front_m: front,
        thermal_stress_mpa: 30_000.0 * 1.0e-5
            * (temp[n-1] - temp[n/2]).abs() * 0.4,
        series,
    }
}

// 6. Spillway hydraulics coupled to foundation.
#[derive(Clone, Debug, Default)]
pub struct SpillwayResult {
    pub discharge_m3s: f64, pub nappe_velocity_ms: f64,
    pub plunge_depth_m: f64, pub scour_m: f64,
    pub foundation_fs: f64, pub series: Vec<[f64; 2]>,
}
pub fn spillway(p: &Params, w: &Wall3dParams, head_m: f64)
    -> SpillwayResult {
    let head = head_m.clamp(0.5, 20.0);
    let crest = p.crest_len_m * 0.35;
    let q = 2.1 * crest * head.powf(1.5);
    let v = 0.85 * (2.0 * 9.81 * p.height_m).sqrt();
    let scour = 0.6 * (q / crest).powf(0.6)
        * (p.height_m / 100.0).sqrt();
    let fs = (2.2 - scour / 12.0).clamp(0.4, 3.0);
    let series: Vec<[f64; 2]> = (0..10).map(|k| {
        let h = 0.5 + k as f64 * 0.5;
        [h, 2.1 * crest * h.powf(1.5)]
    }).collect();
    let _ = w;
    SpillwayResult {
        discharge_m3s: q, nappe_velocity_ms: v,
        plunge_depth_m: scour * 1.4, scour_m: scour,
        foundation_fs: fs, series,
    }
}

// 7. Turbine runner Campbell / stress screening.
#[derive(Clone, Debug, Default)]
pub struct RunnerResult {
    pub runner_diameter_m: f64, pub tip_speed_ms: f64,
    pub blade_freq_hz: f64, pub excitation_hz: f64,
    pub separation_pct: f64, pub stress_mpa: f64,
    pub series: Vec<[f64; 2]>,
}
pub fn runner(p: &Params) -> RunnerResult {
    let q_unit = p.rated_flow_m3s / p.units.max(1.0);
    let d = (q_unit / 12.0).sqrt().clamp(0.8, 10.0);
    let rpm = 6000.0 / (p.height_m.sqrt() * d).clamp(20.0, 750.0);
    let tip = 3.14159265 * d * rpm / 60.0;
    let blade = 38.0 / d + rpm / 60.0 * 2.0;
    let excite = rpm / 60.0 * 13.0; // guide vane passing
    let sep = (blade - excite).abs() / blade.max(1.0) * 100.0;
    let series: Vec<[f64; 2]> = (0..12).map(|k| {
        let f = 0.5 + k as f64 * 0.1;
        [f, blade * f.sqrt()]
    }).collect();
    RunnerResult {
        runner_diameter_m: d, tip_speed_ms: tip,
        blade_freq_hz: blade, excitation_hz: excite,
        separation_pct: sep,
        stress_mpa: 0.004 * tip * tip + p.height_m * 0.08,
        series,
    }
}

// 8. Whole-plant health index.
#[derive(Clone, Debug, Default)]
pub struct DashboardResult {
    pub structure: f64, pub turbine: f64, pub reservoir: f64,
    pub ecology: f64, pub economics: f64, pub overall: f64,
}
pub fn dashboard(p: &Params, w: &Wall3dParams) -> DashboardResult {
    let r = wall3d(p, &coarse(w));
    let o = crate::step(p, &mut crate::State::default(), 1.0);
    let structure = (1.0 - r.max_damage
        - (r.max_vm_mpa / 30.0).min(0.5)).clamp(0.0, 1.0);
    // Unit condition times efficiency against a 0.94 best point.
    let turbine = (o.turbine_health * o.turbine_eta / 0.94).clamp(0.0, 1.0);
    let reservoir = w.water_frac.clamp(0.0, 1.0);
    // Tennant: 30 % of the mean flow keeps a good river habitat.
    let ecology = (p.env_flow_m3s / (0.3 * p.mean_inflow_m3s).max(0.1))
        .clamp(0.0, 1.0);
    // Price against levelised cost: 0.5 where they are equal.
    let economics = p.price_per_mwh
        / (p.price_per_mwh + o.lcoe_per_mwh.max(0.0)).max(1e-9);
    DashboardResult {
        structure, turbine, reservoir, ecology, economics,
        overall: 0.3 * structure + 0.2 * turbine
            + 0.2 * reservoir + 0.15 * ecology + 0.15 * economics,
    }
}

// 9. Story mode scoring from choices bitmask.
#[derive(Clone, Debug, Default)]
pub struct StoryResult {
    pub score: f64, pub energy_twh: f64, pub incidents: f64,
    pub final_health: f64, pub series: Vec<[f64; 2]>,
}
pub fn story(choices: f64) -> StoryResult {
    let mask = choices.max(0.0) as u64;
    let mut health = 1.0f64;
    let mut energy = 0.0;
    let mut incidents = 0.0;
    let mut series = Vec::new();
    for decade in 0..5 {
        let invest = (mask >> decade) & 1 == 1;
        health -= 0.06;
        if invest { health += 0.09; energy -= 0.4; }
        if health < 0.72 { incidents += 1.0; health -= 0.05; }
        energy += 13.0 * health;
        series.push([decade as f64 * 10.0, health]);
    }
    StoryResult {
        score: (health * 60.0 + energy * 0.5
            - incidents * 12.0).clamp(0.0, 100.0),
        energy_twh: energy, incidents,
        final_health: health.clamp(0.0, 1.0), series,
    }
}

// 10. Performance data.
#[derive(Clone, Debug, Default)]
pub struct PerfResult {
    pub coarse_cg: f64, pub medium_cg: f64, pub fine_cg: f64,
    pub coarse_ms_est: f64, pub fine_ms_est: f64,
    pub exports: f64,
}
pub fn perf(p: &Params, w: &Wall3dParams) -> PerfResult {
    let mut cgs = [0.0; 3];
    for (k, d) in [1usize, 2, 3].iter().enumerate() {
        let mut cur = coarse(w);
        cur.density = *d;
        cgs[k] = wall3d(p, &cur).cg_iterations as f64;
    }
    PerfResult {
        coarse_cg: cgs[0], medium_cg: cgs[1], fine_cg: cgs[2],
        coarse_ms_est: cgs[0] * 0.35, fine_ms_est: cgs[2] * 2.2,
        exports: 616.0,
    }
}
