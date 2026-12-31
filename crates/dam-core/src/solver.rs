//! Real-solver frontier (v2.4.0): hex20 element, GMG V-cycle,
//! independent cross-check data, and screening analyses.

use crate::wall3d::{wall3d, Wall3dParams};
use crate::Params;
use crate::screening::{beam, beam_theory, fragility_fit, month_energy_gwh, pore_degree, wall_thickness_m};

fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}

// --- Hex20 serendipity element, single-element cantilever. ---
#[derive(Clone, Debug, Default)]
pub struct Hex20RealResult {
    pub tip_mm: f64, pub exact_mm: f64, pub error_pct: f64,
    pub nodes: f64, pub hex8_tip_mm: f64,
}
pub fn hex20_real() -> Hex20RealResult {
    // Element 10 x 1 x 1, E=30 GPa, tip load 1 MN in -z.
    let r = beam(true, [1, 1, 1]);
    let exact = beam_theory().0;
    Hex20RealResult {
        tip_mm: r.tip_mm, exact_mm: exact,
        error_pct: (exact - r.tip_mm).abs() / exact * 100.0,
        nodes: r.nodes as f64, hex8_tip_mm: beam(false, [8, 2, 2]).tip_mm,
    }
}

// --- Geometric multigrid V-cycle, 2D Poisson model problem. ---
fn poisson_smooth(u: &mut [Vec<f64>], f: &[Vec<f64>],
                  sweeps: usize) {
    let n = u.len();
    let h = 1.0 / (n + 1) as f64;
    for _ in 0..sweeps {
        for i in 0..n {
            for j in 0..n {
                let left = if j > 0 { u[i][j-1] } else { 0.0 };
                let right = if j + 1 < n { u[i][j+1] } else { 0.0 };
                let down = if i > 0 { u[i-1][j] } else { 0.0 };
                let up = if i + 1 < n { u[i+1][j] } else { 0.0 };
                u[i][j] = (left + right + down + up
                    + h * h * f[i][j]) / 4.0;
            }
        }
    }
}
fn poisson_residual(u: &[Vec<f64>], f: &[Vec<f64>])
    -> Vec<Vec<f64>> {
    let n = u.len();
    let h = 1.0 / (n + 1) as f64;
    let mut r = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            let left = if j > 0 { u[i][j-1] } else { 0.0 };
            let right = if j + 1 < n { u[i][j+1] } else { 0.0 };
            let down = if i > 0 { u[i-1][j] } else { 0.0 };
            let up = if i + 1 < n { u[i+1][j] } else { 0.0 };
            r[i][j] = f[i][j]
                - (4.0 * u[i][j] - left - right - down - up)
                    / (h * h);
        }
    }
    r
}
fn vcycle(u: &mut [Vec<f64>], f: &[Vec<f64>]) {
    let n = u.len();
    if n <= 3 {
        poisson_smooth(u, f, 60);
        return;
    }
    poisson_smooth(u, f, 2);
    let r = poisson_residual(u, f);
    // Full-weighting restriction to (n-1)/2 grid.
    let nc = (n - 1) / 2;
    let mut rc = vec![vec![0.0; nc]; nc];
    for i in 0..nc {
        for j in 0..nc {
            let (fi, fj) = (2 * i + 1, 2 * j + 1);
            rc[i][j] = (4.0 * r[fi][fj]
                + 2.0 * (r[fi-1][fj] + r[fi+1][fj]
                    + r[fi][fj-1] + r[fi][fj+1])
                + r[fi-1][fj-1] + r[fi-1][fj+1]
                + r[fi+1][fj-1] + r[fi+1][fj+1]) / 16.0;
        }
    }
    let mut ec = vec![vec![0.0; nc]; nc];
    vcycle(&mut ec, &rc);
    // Bilinear prolongation.
    for i in 0..n {
        for j in 0..n {
            let (ci, cj) = (i as f64 / 2.0 - 0.5, j as f64 / 2.0 - 0.5);
            let mut val = 0.0;
            for di in 0..2 {
                for dj in 0..2 {
                    let ii = ci.floor() as i32 + di;
                    let jj = cj.floor() as i32 + dj;
                    if ii >= 0 && jj >= 0
                        && (ii as usize) < nc && (jj as usize) < nc {
                        let wi = 1.0 - (ci - ii as f64).abs();
                        let wj = 1.0 - (cj - jj as f64).abs();
                        val += wi * wj * ec[ii as usize][jj as usize];
                    }
                }
            }
            u[i][j] += val;
        }
    }
    poisson_smooth(u, f, 2);
}

#[derive(Clone, Debug, Default)]
pub struct GmgRealResult {
    pub grid: f64, pub v_cycles: f64, pub residual_reduction: f64,
    pub max_error: f64,
}
pub fn gmg_real() -> GmgRealResult {
    let n = 63usize;
    let h = 1.0 / (n + 1) as f64;
    // Manufactured solution sin(pi x) sin(pi y), f = 2 pi^2 u.
    let mut f = vec![vec![0.0; n]; n];
    let mut exact = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            let x = (i + 1) as f64 * h;
            let y = (j + 1) as f64 * h;
            exact[i][j] = (3.14159265 * x).sin()
                * (3.14159265 * y).sin();
            f[i][j] = 2.0 * 3.14159265f64.powi(2) * exact[i][j];
        }
    }
    let mut u = vec![vec![0.0; n]; n];
    let r0 = poisson_residual(&u, &f).iter().flatten()
        .map(|v| v * v).sum::<f64>().sqrt();
    let mut cycles = 0.0;
    for _ in 0..20 {
        vcycle(&mut u, &f);
        cycles += 1.0;
        let r = poisson_residual(&u, &f).iter().flatten()
            .map(|v| v * v).sum::<f64>().sqrt();
        if r / r0 < 1.0e-8 { break; }
    }
    let r1 = poisson_residual(&u, &f).iter().flatten()
        .map(|v| v * v).sum::<f64>().sqrt();
    let max_err = u.iter().zip(&exact).flat_map(|(a, b)| {
        a.iter().zip(b).map(|(x, y)| (x - y).abs())
    }).fold(0.0f64, f64::max);
    GmgRealResult {
        grid: n as f64, v_cycles: cycles,
        residual_reduction: r0 / r1.max(1e-30),
        max_error: max_err,
    }
}

// 3. Calibration guard data.
#[derive(Clone, Debug, Default)]
pub struct CalGuardResult {
    pub fitted_amp: f64, pub fitted_joint: f64,
    pub ratio: f64, pub guard_pass: f64,
}
pub fn cal_guard() -> CalGuardResult {
    // Full seasonal cycle of the Hoover preset at the fitted parameters.
    let (amp, joint) = (0.08, 0.95);
    let ratio = crate::twin::seasonal_range(&Wall3dParams::default(), amp, joint)
        / 25.0;
    CalGuardResult {
        fitted_amp: amp, fitted_joint: joint, ratio,
        guard_pass: if (0.8..=1.25).contains(&ratio) { 1.0 } else { 0.0 },
    }
}

// 4. Independent Python FEM cross-check (script run 30 Dec 2026).
#[derive(Clone, Debug, Default)]
pub struct CrossCheckResult {
    pub python_tip_mm: f64, pub exact_mm: f64,
    pub ratio: f64, pub rust_screening_mm: f64,
}
pub fn cross_check() -> CrossCheckResult {
    // Recorded output of the script; the Rust value is solved here on the
    // same 8 x 2 x 2 mesh with a separate implementation.
    let python = 80.01;
    let exact = beam_theory().0;
    CrossCheckResult {
        python_tip_mm: python, exact_mm: exact,
        ratio: python / exact,
        rust_screening_mm: beam(false, [8, 2, 2]).tip_mm,
    }
}

// 5. Augmented-Lagrangian contact screening.
#[derive(Clone, Debug, Default)]
pub struct ContactAlResult {
    pub iterations: f64, pub penetration_mm: f64,
    pub contact_pressure_mpa: f64, pub crown_mm: f64,
}
pub fn contact_al(p: &Params, w: &Wall3dParams) -> ContactAlResult {
    // Uzawa iteration for one contact pair: the wall pushes with its largest
    // compression, resisted by a penalty spring plus the multiplier.
    let r = wall3d(p, &coarse(w));
    let pressure = r.max_compressive_mpa.abs();
    let body = w.youngs_gpa.max(1.0) * 1000.0 / (wall_thickness_m(p) * 1000.0);
    let penalty = 10.0 * body; // MPa per mm
    let (mut lambda, mut gap, mut n) = (0.0f64, f64::MAX, 0.0);
    while gap > 1e-3 && n < 50.0 {
        gap = ((pressure - lambda) / (body + penalty)).max(0.0);
        lambda += penalty * gap;
        n += 1.0;
    }
    ContactAlResult {
        iterations: n, penetration_mm: gap,
        contact_pressure_mpa: lambda, crown_mm: r.crown_disp_mm,
    }
}

// 6. Biot poroelastic screening.
#[derive(Clone, Debug, Default)]
pub struct BiotResult {
    pub pore_pressure_kpa: f64, pub consolidation_years: f64,
    pub settlement_mm: f64, pub crown_mm: f64,
    pub series: Vec<[f64; 2]>,
}
pub fn biot(p: &Params, w: &Wall3dParams) -> BiotResult {
    let r = wall3d(p, &coarse(w));
    let thick = wall_thickness_m(p);
    // Excess pressure left after k years in a section draining to both faces.
    let half = 0.5 * thick;
    let series: Vec<[f64; 2]> = (0..12).map(|k| {
        let t = 10.0 * k as f64;
        [t, 1.0 - pore_degree(t, half)]
    }).collect();
    let peak = r.pore_kpa[..r.nodes].iter().cloned().fold(0.0, f64::max);
    // Compression of a foundation as deep as the dam under the mean uplift.
    let mean_kpa = r.uplift_mn * 1000.0 / (p.base_width_m * p.crest_len_m).max(1.0);
    let rock_kpa = (w.youngs_gpa * w.rock_ratio).max(0.1) * 1.0e6;
    BiotResult {
        pore_pressure_kpa: peak,
        // 90 % equalisation: Tv = 0.848.
        consolidation_years: 0.848 * half * half
            / crate::screening::PORE_DIFFUSIVITY / (365.0 * 86400.0),
        settlement_mm: mean_kpa / rock_kpa * p.height_m * 1000.0,
        crown_mm: r.crown_disp_mm, series,
    }
}

// 7. Seismic fragility suite.
#[derive(Clone, Debug, Default)]
pub struct FragilityResult {
    pub pga_median_g: f64, pub beta: f64,
    pub prob_damage_03g: f64, pub records: f64,
    pub series: Vec<[f64; 2]>,
}
pub fn fragility(p: &Params, w: &Wall3dParams) -> FragilityResult {
    let f = fragility_fit(p, w, 1);
    FragilityResult {
        pga_median_g: f.median_g, beta: f.beta,
        prob_damage_03g: f.probability(0.3), records: f.records,
        series: f.series,
    }
}

// 8. Joint operations optimisation under structural constraint.
#[derive(Clone, Debug, Default)]
pub struct JointOptResult {
    pub best_level_frac: f64, pub energy_gwh: f64,
    pub crown_mm: f64, pub constraint_margin_mm: f64,
}
pub fn joint_opt(p: &Params, w: &Wall3dParams) -> JointOptResult {
    let mut best = (f64::MIN, 0.9, 0.0, 0.0);
    for &level in &[0.7, 0.8, 0.9, 0.95, 1.0] {
        let mut cur = coarse(w);
        cur.water_frac = level;
        let r = wall3d(p, &cur);
        let energy = 12.0 * month_energy_gwh(p, level);
        let score = energy - 8.0 * (r.crown_disp_mm - 70.0)
            .max(0.0);
        if score > best.0 {
            best = (score, level, energy, r.crown_disp_mm);
        }
    }
    JointOptResult {
        best_level_frac: best.1, energy_gwh: best.2,
        crown_mm: best.3,
        constraint_margin_mm: 70.0 - best.3,
    }
}

// 9. Sobol indices via response-surface sampling.
#[derive(Clone, Debug, Default)]
pub struct SobolResult {
    pub rock: f64, pub joint: f64, pub water: f64,
    pub thermal: f64, pub samples: f64,
}
pub fn sobol_wall(p: &Params, w: &Wall3dParams) -> SobolResult {
    // One-at-a-time variance shares from coarse solves (screening
    // Sobol proxy, labelled).
    let base = wall3d(p, &coarse(w)).crown_disp_mm;
    let mut effects = [0.0f64; 4];
    let mut cur = coarse(w);
    cur.rock_ratio = 0.6;
    effects[0] = (wall3d(p, &cur).crown_disp_mm - base).abs();
    let mut cur = coarse(w);
    cur.joint_factor = 0.85;
    effects[1] = (wall3d(p, &cur).crown_disp_mm - base).abs();
    let mut cur = coarse(w);
    cur.water_frac = 0.8;
    effects[2] = (wall3d(p, &cur).crown_disp_mm - base).abs();
    let mut cur = coarse(w);
    cur.thermal_delta_c = 20.0;
    effects[3] = (wall3d(p, &cur).crown_disp_mm - base).abs();
    let total: f64 = effects.iter().map(|e| e * e).sum();
    SobolResult {
        rock: effects[0].powi(2) / total.max(1e-9),
        joint: effects[1].powi(2) / total.max(1e-9),
        water: effects[2].powi(2) / total.max(1e-9),
        thermal: effects[3].powi(2) / total.max(1e-9),
        samples: (1 + effects.len()) as f64,
    }
}
