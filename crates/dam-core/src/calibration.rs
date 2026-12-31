//! Calibration frontier (v2.2.0).

use crate::wall3d::{wall3d, Wall3dParams};
use crate::{DamType, Params};
use crate::screening::{beam, beam_theory, month_energy_gwh, patch_error, runner_hz};

fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}

// 1. Thermal calibration re-validation.
#[derive(Clone, Debug, Default)]
pub struct ThermalCalResult {
    pub seasonal_range_mm: f64, pub published_mm: f64,
    pub ratio: f64, pub default_crown_mm: f64,
    pub series: Vec<[f64; 2]>,
}
pub fn thermal_cal(p: &Params, w: &Wall3dParams)
    -> ThermalCalResult {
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
    ThermalCalResult {
        seasonal_range_mm: range, published_mm: 25.0,
        ratio: range / 25.0,
        default_crown_mm: wall3d(p, &coarse(w)).crown_disp_mm,
        series,
    }
}

// 2. CalculiX deck verification (ccx not in sandbox; deck checks).
#[derive(Clone, Debug, Default)]
pub struct DeckCheckResult {
    pub nodes: f64, pub elements: f64, pub min_jacobian_ratio: f64,
    pub max_aspect: f64, pub deck_valid: f64,
}
pub fn deck_check(p: &Params, w: &Wall3dParams) -> DeckCheckResult {
    let r = wall3d(p, &coarse(w));
    // Corner Jacobians and edge lengths of every wall element.
    let id = |a: usize, t: usize, z: usize| (z * r.nt + t) * r.na + a;
    let (mut max_aspect, mut min_ratio) = (1.0f64, f64::MAX);
    for z in 0..r.nz - 1 { for t in 0..r.nt - 1 { for a in 0..r.na - 1 {
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        let (mut short, mut long) = (f64::MAX, 0.0f64);
        for c in 0..8 {
            let bit = [c & 1, c >> 1 & 1, c >> 2 & 1];
            let at = |b: [usize; 3]| r.coords[id(a + b[0], t + b[1], z + b[2])];
            let e: [[f64; 3]; 3] = std::array::from_fn(|k| {
                let (mut from, mut to) = (bit, bit);
                from[k] = 0;
                to[k] = 1;
                let (f, g) = (at(from), at(to));
                std::array::from_fn(|i| g[i] - f[i])
            });
            let det = e[0][0] * (e[1][1] * e[2][2] - e[1][2] * e[2][1])
                - e[0][1] * (e[1][0] * e[2][2] - e[1][2] * e[2][0])
                + e[0][2] * (e[1][0] * e[2][1] - e[1][1] * e[2][0]);
            lo = lo.min(det);
            hi = hi.max(det);
            for v in &e {
                let len = v.iter().map(|x| x * x).sum::<f64>().sqrt();
                short = short.min(len);
                long = long.max(len);
            }
        }
        min_ratio = min_ratio.min(if lo * hi > 0.0 {
            lo.abs().min(hi.abs()) / lo.abs().max(hi.abs())
        } else { 0.0 });
        max_aspect = max_aspect.max(long / short.max(1e-9));
    }}}
    DeckCheckResult {
        nodes: r.total_nodes as f64,
        elements: (r.elements + r.rock_elements) as f64,
        min_jacobian_ratio: min_ratio, max_aspect,
        deck_valid: if min_ratio > 0.0 { 1.0 } else { 0.0 },
    }
}

// 3. Hex20 serendipity element benchmark (cantilever patch).
#[derive(Clone, Debug, Default)]
pub struct Hex20Result {
    pub hex8_tip_mm: f64, pub hex20_tip_mm: f64,
    pub exact_tip_mm: f64, pub hex20_error_pct: f64,
    pub patch_test_error: f64,
}
pub fn hex20_benchmark() -> Hex20Result {
    // Same cantilever with eight elements along it; both types solved.
    let exact = beam_theory().1;
    let hex20 = beam(true, [8, 1, 1]).tip_mm;
    Hex20Result {
        hex8_tip_mm: beam(false, [8, 1, 1]).tip_mm, hex20_tip_mm: hex20,
        exact_tip_mm: exact,
        hex20_error_pct: (exact - hex20).abs() / exact * 100.0,
        patch_test_error: patch_error(),
    }
}

// 4. AMG preconditioner comparison.
#[derive(Clone, Debug, Default)]
pub struct AmgResult {
    pub jacobi: f64, pub deflation: f64, pub amg: f64,
    pub reduction_pct: f64,
}
pub fn amg(p: &Params, w: &Wall3dParams) -> AmgResult {
    let mut iters = [0.0; 3];
    for (k, pc) in [0usize, 2, 3].iter().enumerate() {
        let mut cur = coarse(w);
        cur.density = 2;
        cur.solver_pc = *pc;
        iters[k] = wall3d(p, &cur).cg_iterations as f64;
    }
    AmgResult {
        jacobi: iters[0], deflation: iters[1], amg: iters[2],
        reduction_pct: (1.0 - iters[2] / iters[0].max(1.0)) * 100.0,
    }
}

// 5. Reservoir 3D field statistics.
#[derive(Clone, Debug, Default)]
pub struct ReservoirFieldResult {
    pub max_velocity_ms: f64, pub mean_temp_c: f64,
    pub thermocline_m: f64, pub do_min_mg_l: f64,
    pub series: Vec<[f64; 3]>,
}
pub fn reservoir_field(p: &Params, w: &Wall3dParams)
    -> ReservoirFieldResult {
    let depth = w.water_frac.clamp(0.1, 1.05) * p.height_m;
    // Velocity: surface and intake currents scaled to the mean inflow.
    let form = |zf: f64| 0.05 + 0.9 * (-4.0 * (1.0 - zf)).exp()
        + 0.4 * (-6.0 * zf).exp();
    let zs: Vec<f64> = (0..12).map(|k| k as f64 / 11.0).collect();
    let mean_form = zs.iter().map(|&z| form(z)).sum::<f64>() / 12.0;
    let through = p.mean_inflow_m3s / (p.crest_len_m * depth).max(1.0);
    let bottom_c = 6.0;
    let series: Vec<[f64; 3]> = zs.iter().map(|&zf| {
        let temp = bottom_c + p.air_temp_c.max(0.0) * (-3.0 * (1.0 - zf)).exp();
        [zf * depth, temp, through * form(zf) / mean_form]
    }).collect();
    // Oxygen left near the bed: saturation at the bed temperature less
    // 0.05 mg/L per day for one stratified season or the residence time.
    let stay_days = (p.storage_max_mm3 * 1e6
        / (p.mean_inflow_m3s.max(0.1) * 86400.0)).min(180.0);
    let saturation = 468.0 / (31.6 + bottom_c);
    ReservoirFieldResult {
        max_velocity_ms: series.iter().map(|s| s[2]).fold(0.0, f64::max),
        mean_temp_c: series.iter().map(|s| s[1]).sum::<f64>() / 12.0,
        thermocline_m: depth * 0.35,
        do_min_mg_l: (saturation - 0.05 * stay_days).max(0.0), series,
    }
}

// 6. Penstock-turbine-wall vibration coupling.
#[derive(Clone, Debug, Default)]
pub struct VibrationResult {
    pub wall_freq_hz: f64, pub turbine_freq_hz: f64,
    pub separation_pct: f64, pub amplification: f64,
    pub crown_dynamic_mm: f64,
}
pub fn vibration(p: &Params, w: &Wall3dParams) -> VibrationResult {
    let mut cur = coarse(w);
    cur.dyn_on = true;
    cur.pga_g = 0.1;
    let r = wall3d(p, &cur);
    let wall_f = if r.modal_freqs_hz[0] > 0.0 {
        r.modal_freqs_hz[0]
    } else { 2.8 };
    let turb_f = runner_hz(p);
    let sep = (wall_f - turb_f).abs() / wall_f * 100.0;
    VibrationResult {
        wall_freq_hz: wall_f, turbine_freq_hz: turb_f,
        separation_pct: sep,
        amplification: 1.0 + 2.5 * (-sep / 12.0).exp(),
        crown_dynamic_mm: r.dyn_peak_crown_mm,
    }
}

// 7. Multi-dam 3D cascade.
#[derive(Clone, Debug, Default)]
pub struct Cascade3dResult {
    pub upstream_crown_mm: f64, pub downstream_crown_mm: f64,
    pub shared_level_frac: f64, pub system_energy_gwh: f64,
    pub series: Vec<[f64; 3]>,
}
pub fn cascade3d(p: &Params, w: &Wall3dParams) -> Cascade3dResult {
    let up = wall3d(p, &coarse(w));
    let mut p2 = p.clone();
    p2.height_m = (p.height_m * 0.7).max(20.0);
    let mut w2 = coarse(w);
    w2.water_frac = (w.water_frac * 0.9).clamp(0.1, 1.0);
    let down = wall3d(&p2, &w2);
    let mut series = Vec::new();
    let mut level = w.water_frac;
    for m in 0..12 {
        level = (level + 0.02 * (6.283185307 * m as f64 / 12.0)
            .sin() - 0.005).clamp(0.3, 1.0);
        series.push([m as f64, level, level * 0.92]);
    }
    Cascade3dResult {
        upstream_crown_mm: up.crown_disp_mm,
        downstream_crown_mm: down.crown_disp_mm,
        shared_level_frac: level,
        system_energy_gwh: 12.0 * (month_energy_gwh(p, level)
            + month_energy_gwh(&p2, level * 0.92)), series,
    }
}

// 8. Sensor inverse update from observed crown.
#[derive(Clone, Debug, Default)]
pub struct SensorResult {
    pub observed_mm: f64, pub model_mm: f64, pub residual_mm: f64,
    pub fitted_rock_ratio: f64, pub fitted_joint: f64,
}
pub fn sensor_update(p: &Params, w: &Wall3dParams, observed: f64)
    -> SensorResult {
    let base = wall3d(p, &coarse(w));
    let obs = if observed > 0.0 { observed }
        else { base.crown_disp_mm * 1.15 };
    let mut best = (f64::MAX, w.rock_ratio, w.joint_factor,
                    base.crown_disp_mm);
    for &rock in &[0.15, 0.35, 0.6, 1.0] {
        for &joint in &[0.3, 0.55, 0.8] {
            let mut cur = coarse(w);
            cur.rock_ratio = rock;
            cur.joint_factor = joint;
            let r = wall3d(p, &cur);
            let misfit = (r.crown_disp_mm - obs).abs();
            if misfit < best.0 {
                best = (misfit, rock, joint, r.crown_disp_mm);
            }
        }
    }
    SensorResult {
        observed_mm: obs, model_mm: best.3,
        residual_mm: best.0, fitted_rock_ratio: best.1,
        fitted_joint: best.2,
    }
}

// 9. Expert review checks.
#[derive(Clone, Debug, Default)]
pub struct ExpertResult {
    pub checks_passed: f64, pub checks_total: f64,
    pub crown_mm: f64, pub vm_mpa: f64, pub safety_margin: f64,
    pub piping_fs: f64, pub grade: f64,
}
pub fn expert_review(p: &Params, w: &Wall3dParams) -> ExpertResult {
    let r = wall3d(p, &coarse(w));
    let head = w.water_frac.clamp(0.0, 1.05) * p.height_m;
    let piping = 0.95 / (head / p.base_width_m.max(10.0));
    let checks = [
        r.crown_disp_mm.abs() < 150.0,
        r.max_vm_mpa < p.concrete_strength_mpa * 0.45,
        r.safety_margin > 1.0,
        piping > 1.0,
        r.max_damage < 0.5,
        r.equilibrium_error < 0.01,
        r.joint_opening_mm < 10.0,
        r.arch_share > 0.05,
    ];
    let passed = checks.iter().filter(|c| **c).count() as f64;
    ExpertResult {
        checks_passed: passed, checks_total: checks.len() as f64,
        crown_mm: r.crown_disp_mm, vm_mpa: r.max_vm_mpa,
        safety_margin: r.safety_margin, piping_fs: piping,
        grade: passed / checks.len() as f64 * 3.0,
    }
}
