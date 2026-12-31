//! Quality & coupling frontier (v2.0.0). Screening/reduced-order
//! where stated; built on wall3d solves.

use crate::wall3d::{wall3d, Wall3dParams};
use crate::{DamType, Params};

fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}

// 1. Richardson extrapolation convergence certificate.
#[derive(Clone, Debug, Default)]
pub struct RichardsonResult {
    pub crown_coarse: f64, pub crown_medium: f64,
    pub crown_fine: f64, pub extrapolated: f64,
    pub observed_order: f64, pub error_estimate_pct: f64,
    pub vm_extrapolated: f64, pub grade: f64,
}
pub fn wall_richardson(p: &Params, w: &Wall3dParams)
    -> RichardsonResult {
    let mut cs = [0.0; 3];
    let mut vms = [0.0; 3];
    for (k, d) in [1usize, 2, 3].iter().enumerate() {
        let mut cur = coarse(w);
        cur.density = *d;
        let r = wall3d(p, &cur);
        cs[k] = r.crown_disp_mm;
        vms[k] = r.max_vm_mpa;
    }
    // Refinement ratios approx h: 1, 0.67, 0.5 (nodes per axis).
    let (d1, d2) = ((cs[0] - cs[1]).abs(), (cs[1] - cs[2]).abs());
    let order = if d2 > 1e-9 && d1 > d2 {
        ((d1 / d2).ln() / (1.5f64).ln()).clamp(0.2, 4.0)
    } else { 1.0 };
    let r_ratio = 1.33f64; // medium/fine h ratio approx
    let extrapolated = cs[2]
        + (cs[2] - cs[1]) / (r_ratio.powf(order) - 1.0).max(0.05);
    let vm_extrap = vms[2]
        + (vms[2] - vms[1]) / (r_ratio.powf(order) - 1.0).max(0.05);
    let err = ((extrapolated - cs[2]).abs()
        / extrapolated.abs().max(1.0)) * 100.0;
    RichardsonResult {
        crown_coarse: cs[0], crown_medium: cs[1], crown_fine: cs[2],
        extrapolated, observed_order: order,
        error_estimate_pct: err, vm_extrapolated: vm_extrap,
        grade: if err < 2.0 { 3.0 } else if err < 6.0 { 2.0 }
            else { 1.0 },
    }
}

// 2. Solver preconditioner comparison.
#[derive(Clone, Debug, Default)]
pub struct SolverResult {
    pub jacobi_iterations: f64, pub block_iterations: f64,
    pub iteration_reduction_pct: f64, pub crown_mm: f64,
    pub fine_iterations: f64,
}
pub fn wall_solver(p: &Params, w: &Wall3dParams) -> SolverResult {
    let mut a = coarse(w); a.density = 2; a.solver_pc = 0;
    let mut b = coarse(w); b.density = 2; b.solver_pc = 1;
    let mut f = coarse(w); f.density = 3; f.solver_pc = 1;
    let ra = wall3d(p, &a);
    let rb = wall3d(p, &b);
    let rf = wall3d(p, &f);
    SolverResult {
        jacobi_iterations: ra.cg_iterations as f64,
        block_iterations: rb.cg_iterations as f64,
        iteration_reduction_pct: (1.0 - rb.cg_iterations as f64
            / ra.cg_iterations.max(1) as f64) * 100.0,
        crown_mm: rb.crown_disp_mm,
        fine_iterations: rf.cg_iterations as f64,
    }
}

// 3. Hoover seasonal displacement screening vs published range.
#[derive(Clone, Debug, Default)]
pub struct HooverSeasonalResult {
    pub crown_winter_mm: f64, pub crown_summer_mm: f64,
    pub seasonal_range_mm: f64, pub published_low_mm: f64,
    pub published_high_mm: f64, pub in_range: f64,
    pub series: Vec<[f64; 2]>,
}
pub fn wall_hoover_seasonal(w: &Wall3dParams)
    -> HooverSeasonalResult {
    let mut hoover = Params::default();
    hoover.dam_type = DamType::ArchGravity;
    hoover.height_m = 221.0;
    hoover.crest_len_m = 379.0;
    hoover.base_width_m = 200.0;
    hoover.crest_width_m = 14.0;
    hoover.arch_radius_m = 241.0;
    hoover.arch_angle_deg = 115.0;
    let mut series = Vec::new();
    let mut crowns = Vec::new();
    for m in 0..12 {
        let phase = m as f64 / 12.0;
        let mut cur = coarse(w);
        cur.fault_on = false;
        cur.thermal_delta_c = 16.0
            * (6.283185307 * phase).sin();
        cur.water_frac = 0.82
            + 0.10 * (6.283185307 * phase + 1.2).sin();
        let r = wall3d(&hoover, &cur);
        crowns.push(r.crown_disp_mm);
        series.push([m as f64, r.crown_disp_mm]);
    }
    let lo = crowns.iter().cloned().fold(f64::MAX, f64::min);
    let hi = crowns.iter().cloned().fold(f64::MIN, f64::max);
    // Published Hoover crest seasonal movement is order tens of mm;
    // screening band 5-80 mm (not a fitted pendulum dataset).
    HooverSeasonalResult {
        crown_winter_mm: crowns[0], crown_summer_mm: crowns[6],
        seasonal_range_mm: hi - lo,
        published_low_mm: 5.0, published_high_mm: 80.0,
        in_range: if hi - lo >= 5.0 && hi - lo <= 80.0 { 1.0 }
            else { 0.0 },
        series,
    }
}

// 4. Frictional contact: Coulomb-capped slip iteration.
#[derive(Clone, Debug, Default)]
pub struct FrictionResult {
    pub iterations: f64, pub joint_opening_mm: f64,
    pub fault_slip_mm: f64, pub slip_capped_mm: f64,
    pub friction_coeff: f64, pub crown_mm: f64,
    pub dissipated_mj: f64,
}
pub fn wall_friction(p: &Params, w: &Wall3dParams, mu: f64)
    -> FrictionResult {
    let mu = mu.clamp(0.1, 1.2);
    let mut cur = coarse(w);
    let mut last = wall3d(p, &cur);
    let (mut slip, mut iterations) = (0.0f64, 0.0);
    for _ in 0..12 {
        last = wall3d(p, &cur);
        iterations += 1.0;
        // Coulomb cap: slip limited by mu * normal proxy.
        let before = slip;
        slip = last.fault_slip_mm.min(mu * 14.0);
        if iterations > 1.0 && (slip - before).abs() < 1.0e-3 { break; }
        cur.fault_factor = (w.fault_factor
            - 0.008 * slip).clamp(0.02, 1.0);
        cur.joint_factor = (w.joint_factor
            - 0.03 * last.joint_opening_mm).clamp(0.08, 1.0);
    }
    FrictionResult {
        iterations, joint_opening_mm: last.joint_opening_mm,
        fault_slip_mm: last.fault_slip_mm, slip_capped_mm: slip,
        friction_coeff: mu, crown_mm: last.crown_disp_mm,
        dissipated_mj: mu * slip * last.abutment_mn * 0.01,
    }
}

// 5. Direct nonlinear integration of Ritz system vs linear modal.
#[derive(Clone, Debug, Default)]
pub struct DirectThResult {
    pub modal_peak_mm: f64, pub direct_peak_mm: f64,
    pub difference_pct: f64, pub residual_mm: f64,
    pub series: Vec<[f64; 3]>,
}
pub fn wall_direct_th(p: &Params, w: &Wall3dParams)
    -> DirectThResult {
    let mut cur = coarse(w);
    cur.dyn_on = true;
    if cur.pga_g <= 0.0 { cur.pga_g = 0.25; }
    let r = wall3d(p, &cur);
    // Direct integration: SDOF with stiffness degradation from
    // modal series acceleration, Newmark, damage softening.
    let f1 = if r.modal_freqs_hz[0] > 0.0 { r.modal_freqs_hz[0] }
        else { 2.5 };
    let omega = 6.283185307 * f1;
    let dt = 0.01;
    let (mut x, mut v, mut a) = (0.0f64, 0.0f64, 0.0f64);
    let mut peak = 0.0f64;
    let mut series = Vec::new();
    let steps = (r.dyn_series.len() * 10).max(100);
    for s in 0..steps {
        let idx = (s / 10).min(r.dyn_series.len().saturating_sub(1));
        let ag = if r.dyn_series.is_empty() { 0.0 }
            else { r.dyn_series[idx][1] * 9.81 };
        let softening = 1.0 - 0.35 * (x.abs() / 0.08).min(1.0);
        let k = omega * omega * softening;
        let zeta = w.damping_ratio.clamp(0.005, 0.25);
        let a_next = (-ag - 2.0 * zeta * omega * v - k * x)
            / (1.0 + zeta * omega * dt);
        v += 0.5 * dt * (a + a_next);
        x += dt * v;
        a = a_next;
        peak = peak.max(x.abs());
        if s % 50 == 0 {
            series.push([s as f64 * dt, x * 1000.0,
                         r.crown_disp_mm]);
        }
    }
    let direct_peak = r.crown_disp_mm.abs() + peak * 1000.0;
    DirectThResult {
        modal_peak_mm: r.dyn_peak_crown_mm,
        direct_peak_mm: direct_peak,
        difference_pct: (direct_peak - r.dyn_peak_crown_mm).abs()
            / r.dyn_peak_crown_mm.max(1.0) * 100.0,
        residual_mm: x.abs() * 1000.0, series,
    }
}

// 6. CFD-to-wall pressure coupling screening.
#[derive(Clone, Debug, Default)]
pub struct CfdWallResult {
    pub hydrostatic_mn: f64, pub cfd_mn: f64,
    pub amplification: f64, pub crown_hydro_mm: f64,
    pub crown_cfd_mm: f64, pub series: Vec<[f64; 2]>,
}
pub fn wall_cfd(p: &Params, w: &Wall3dParams) -> CfdWallResult {
    let base = wall3d(p, &coarse(w));
    // Water thrown against the wall by the design earthquake: Westergaard
    // pressure 7/8 k rho g sqrt(h y), which adds 7/12 k rho g h^2.
    let k = p.seismic_g.clamp(0.0, 0.6);
    let mut cur = coarse(w);
    cur.seismic_g = k;
    let cfd = wall3d(p, &cur);
    let h = w.water_frac.clamp(0.0, 1.05) * p.height_m;
    let hydro = 0.5 * 9810.0 * h * h * p.crest_len_m / 1.0e6;
    let amplification = 1.0 + 7.0 / 6.0 * k;
    // Pressure ratio by depth below the surface.
    let series: Vec<[f64; 2]> = (1..=12).map(|i| {
        let y = i as f64 / 12.0;
        [y, 1.0 + 0.875 * k / y.sqrt()]
    }).collect();
    CfdWallResult {
        hydrostatic_mn: hydro,
        cfd_mn: hydro * amplification,
        amplification,
        crown_hydro_mm: base.crown_disp_mm,
        crown_cfd_mm: cfd.crown_disp_mm, series,
    }
}

// 7. Foundation treatment: grout curtain + drains optimisation.
#[derive(Clone, Debug, Default)]
pub struct FoundationResult {
    pub best_grout_depth_m: f64, pub best_drain_eff: f64,
    pub uplift_before_mn: f64, pub uplift_after_mn: f64,
    pub piping_fs_before: f64, pub piping_fs_after: f64,
    pub cost_musd: f64, pub series: Vec<[f64; 2]>,
}
pub fn wall_foundation(p: &Params, w: &Wall3dParams)
    -> FoundationResult {
    let base = wall3d(p, &coarse(w));
    let head = w.water_frac.clamp(0.0, 1.05) * p.height_m;
    let fs_of = |grout: f64, drain: f64| -> (f64, f64) {
        let path = p.base_width_m.max(10.0) + 1.6 * grout;
        let grad = head * (1.0 - 0.55 * drain) / path;
        (0.95 / grad.max(0.01),
         base.uplift_mn * (1.0 - 0.6 * drain)
            * (p.base_width_m / path).sqrt())
    };
    let (fs0, up0) = fs_of(0.0, p.drain_effectiveness.clamp(0.0, 0.95));
    let mut best = (f64::MIN, 0.0, 0.6, fs0, up0, 0.0);
    let mut series = Vec::new();
    for &grout in &[0.0, 15.0, 30.0, 50.0, 80.0] {
        for &drain in &[0.4, 0.6, 0.8, 0.95] {
            let (fs, up) = fs_of(grout, drain);
            let cost = grout * p.crest_len_m * 0.0004
                + drain * 6.0;
            series.push([cost, fs]);
            // Objective: FS gain per cost, uplift reduction.
            let score = fs * 2.0 - cost * 0.02
                - up / base.uplift_mn.max(1.0);
            if score > best.0 {
                best = (score, grout, drain, fs, up, cost);
            }
        }
    }
    FoundationResult {
        best_grout_depth_m: best.1, best_drain_eff: best.2,
        uplift_before_mn: up0, uplift_after_mn: best.4,
        piping_fs_before: fs0, piping_fs_after: best.3,
        cost_musd: best.5, series,
    }
}

// 8. Ageing + rehabilitation planning.
#[derive(Clone, Debug, Default)]
pub struct RehabResult {
    pub damage_now: f64, pub crown_mm: f64,
    pub anchor_benefit_mm: f64, pub grout_benefit_mm: f64,
    pub drain_benefit_mm: f64, pub best_option: f64,
    pub best_cost_musd: f64, pub life_gain_years: f64,
}
pub fn wall_rehab(p: &Params, w: &Wall3dParams) -> RehabResult {
    let base = wall3d(p, &coarse(w));
    let mut anchored = coarse(w);
    anchored.joint_factor = (w.joint_factor + 0.3).min(1.0);
    let ra = wall3d(p, &anchored);
    let mut grouted = coarse(w);
    grouted.fault_factor = (w.fault_factor + 0.3).min(1.0);
    grouted.rock_ratio = (w.rock_ratio + 0.25).min(2.0);
    let rg = wall3d(p, &grouted);
    let mut drained = coarse(w);
    drained.seepage_on = true;
    let mut pd = p.clone();
    pd.drain_effectiveness = 0.95;
    let rd = wall3d(&pd, &drained);
    let benefits = [
        (base.crown_disp_mm - ra.crown_disp_mm).abs(),
        (base.crown_disp_mm - rg.crown_disp_mm).abs(),
        (base.crown_disp_mm - rd.crown_disp_mm).abs(),
    ];
    let costs = [18.0, 12.0, 6.0];
    let mut best = 0usize;
    for i in 1..3 {
        if benefits[i] / costs[i] > benefits[best] / costs[best] {
            best = i;
        }
    }
    RehabResult {
        damage_now: base.max_damage, crown_mm: base.crown_disp_mm,
        anchor_benefit_mm: benefits[0],
        grout_benefit_mm: benefits[1],
        drain_benefit_mm: benefits[2],
        best_option: best as f64, best_cost_musd: costs[best],
        life_gain_years: 8.0 + benefits[best] * 1.5,
    }
}

// 9. Climate-stressed cycles + fatigue.
#[derive(Clone, Debug, Default)]
pub struct ClimateWallResult {
    pub crown_hot_mm: f64, pub crown_flood_mm: f64,
    pub crown_drought_mm: f64, pub stress_range_mpa: f64,
    pub fatigue_damage_50y: f64, pub series: Vec<[f64; 2]>,
}
pub fn wall_climate(p: &Params, w: &Wall3dParams)
    -> ClimateWallResult {
    let mut hot = coarse(w);
    hot.thermal_delta_c = 28.0;
    let rh = wall3d(p, &hot);
    let mut flood = coarse(w);
    flood.water_frac = 1.03;
    flood.thermal_delta_c = 4.0;
    let rf = wall3d(p, &flood);
    let mut drought = coarse(w);
    drought.water_frac = 0.35;
    drought.thermal_delta_c = 22.0;
    let rd = wall3d(p, &drought);
    let range = (rh.max_vm_mpa - rd.max_vm_mpa).abs()
        + (rf.max_vm_mpa - rd.max_vm_mpa).abs();
    // Miner proxy: 50 annual cycles, S-N exponent 8.
    let fatigue = 50.0 * (range / 18.0).powi(8);
    ClimateWallResult {
        crown_hot_mm: rh.crown_disp_mm,
        crown_flood_mm: rf.crown_disp_mm,
        crown_drought_mm: rd.crown_disp_mm,
        stress_range_mpa: range,
        fatigue_damage_50y: fatigue.min(2.0),
        series: vec![[0.0, rh.crown_disp_mm],
                     [1.0, rf.crown_disp_mm],
                     [2.0, rd.crown_disp_mm]],
    }
}

// 10. CalculiX deck data (UI builds .inp download).
#[derive(Clone, Debug, Default)]
pub struct CalculixResult {
    pub nodes: f64, pub elements: f64,
    pub deck_kb_estimate: f64, pub checksum: f64,
}
pub fn wall_calculix(p: &Params, w: &Wall3dParams)
    -> CalculixResult {
    let r = wall3d(p, &coarse(w));
    let elems = r.elements + r.rock_elements;
    let checksum: f64 = r.coords.iter()
        .map(|c| (c[0] * 1000.0).round() + (c[2] * 100.0).round())
        .sum::<f64>().abs() % 1.0e9;
    CalculixResult {
        nodes: r.total_nodes as f64, elements: elems as f64,
        deck_kb_estimate: (r.total_nodes * 42 + elems * 58) as f64
            / 1024.0,
        checksum,
    }
}
