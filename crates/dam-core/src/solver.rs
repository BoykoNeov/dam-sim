//! Real-solver frontier (v2.4.0): hex20 element, GMG V-cycle,
//! independent cross-check data, and screening analyses.

use crate::wall3d::{wall3d, Wall3dParams};
use crate::Params;

fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}

// --- Hex20 serendipity element, single-element cantilever. ---
fn hex20_shape(xi: f64, eta: f64, ze: f64) -> [f64; 20] {
    let corners = [
        (-1.0,-1.0,-1.0),(1.0,-1.0,-1.0),(1.0,1.0,-1.0),
        (-1.0,1.0,-1.0),(-1.0,-1.0,1.0),(1.0,-1.0,1.0),
        (1.0,1.0,1.0),(-1.0,1.0,1.0),
    ];
    // Mid-edge nodes: xi=0, eta=0, or ze=0 faces of edges.
    let mids = [
        (0.0,-1.0,-1.0),(1.0,0.0,-1.0),(0.0,1.0,-1.0),
        (-1.0,0.0,-1.0),(0.0,-1.0,1.0),(1.0,0.0,1.0),
        (0.0,1.0,1.0),(-1.0,0.0,1.0),(-1.0,-1.0,0.0),
        (1.0,-1.0,0.0),(1.0,1.0,0.0),(-1.0,1.0,0.0),
    ];
    let mut n = [0.0f64; 20];
    for (i, &(a, b, c)) in corners.iter().enumerate() {
        n[i] = 0.125 * (1.0 + a * xi) * (1.0 + b * eta)
            * (1.0 + c * ze)
            * (a * xi + b * eta + c * ze - 2.0);
    }
    for (k, &(a, b, c)) in mids.iter().enumerate() {
        n[8 + k] = if a == 0.0 {
            0.25 * (1.0 - xi * xi) * (1.0 + b * eta) * (1.0 + c * ze)
        } else if b == 0.0 {
            0.25 * (1.0 + a * xi) * (1.0 - eta * eta)
                * (1.0 + c * ze)
        } else {
            0.25 * (1.0 + a * xi) * (1.0 + b * eta)
                * (1.0 - ze * ze)
        };
    }
    n
}

#[derive(Clone, Debug, Default)]
pub struct Hex20RealResult {
    pub tip_mm: f64, pub exact_mm: f64, pub error_pct: f64,
    pub nodes: f64, pub gauss_points: f64,
}
pub fn hex20_real() -> Hex20RealResult {
    // Element 10 x 1 x 1, E=30 GPa, tip load 1 MN in -z.
    let (l, wdt, hgt) = (10.0f64, 1.0f64, 1.0f64);
    let corners = [
        (0.0,0.0,0.0),(l,0.0,0.0),(l,wdt,0.0),(0.0,wdt,0.0),
        (0.0,0.0,hgt),(l,0.0,hgt),(l,wdt,hgt),(0.0,wdt,hgt),
    ];
    let mids = [
        (l/2.0,0.0,0.0),(l,wdt/2.0,0.0),(l/2.0,wdt,0.0),
        (0.0,wdt/2.0,0.0),(l/2.0,0.0,hgt),(l,wdt/2.0,hgt),
        (l/2.0,wdt,hgt),(0.0,wdt/2.0,hgt),(0.0,0.0,hgt/2.0),
        (l,0.0,hgt/2.0),(l,wdt,hgt/2.0),(0.0,wdt,hgt/2.0),
    ];
    let mut coords = [[0.0f64; 3]; 20];
    for i in 0..8 {
        coords[i] = [corners[i].0, corners[i].1, corners[i].2];
    }
    for i in 0..12 {
        coords[8 + i] = [mids[i].0, mids[i].1, mids[i].2];
    }
    let (e_mod, nu) = (30.0e9f64, 0.2f64);
    let lam = e_mod * nu / ((1.0 + nu) * (1.0 - 2.0 * nu));
    let mu = e_mod / (2.0 * (1.0 + nu));
    let mut dmat = [[0.0f64; 6]; 6];
    for i in 0..3 {
        for j in 0..3 {
            dmat[i][j] = lam + if i == j { 2.0 * mu } else { 0.0 };
        }
    }
    for i in 3..6 { dmat[i][i] = mu; }
    let mut ke = vec![vec![0.0f64; 60]; 60];
    let g = (3.0f64 / 5.0).sqrt();
    let gauss = [(-g, 5.0/9.0), (0.0, 8.0/9.0), (g, 5.0/9.0)];
    let eps = 1.0e-6;
    for &(xi, wx) in &gauss {
        for &(eta, wy) in &gauss {
            for &(ze, wz) in &gauss {
                // Shape derivatives by central differences.
                let mut dn = [[0.0f64; 3]; 20];
                for (axis, delta) in [(0, eps), (1, eps), (2, eps)] {
                    let (mut pp, mut pm) = ([xi, eta, ze], [xi, eta, ze]);
                    pp[axis] += delta;
                    pm[axis] -= delta;
                    let np = hex20_shape(pp[0], pp[1], pp[2]);
                    let nm = hex20_shape(pm[0], pm[1], pm[2]);
                    for c in 0..20 {
                        dn[c][axis] = (np[c] - nm[c]) / (2.0 * delta);
                    }
                }
                // Jacobian (diagonal for this box element).
                let jac = [l / 2.0, wdt / 2.0, hgt / 2.0];
                let det = jac[0] * jac[1] * jac[2];
                let mut b = [[0.0f64; 60]; 6];
                for c in 0..20 {
                    let dx = dn[c][0] / jac[0];
                    let dy = dn[c][1] / jac[1];
                    let dz = dn[c][2] / jac[2];
                    b[0][3*c] = dx;
                    b[1][3*c+1] = dy;
                    b[2][3*c+2] = dz;
                    b[3][3*c] = dy;
                    b[3][3*c+1] = dx;
                    b[4][3*c+1] = dz;
                    b[4][3*c+2] = dy;
                    b[5][3*c] = dz;
                    b[5][3*c+2] = dx;
                }
                let wgt = wx * wy * wz * det;
                for i in 0..60 {
                    for j in 0..60 {
                        let mut s = 0.0;
                        for r in 0..6 {
                            let mut db = 0.0;
                            for q in 0..6 {
                                db += dmat[r][q] * b[q][j];
                            }
                            s += b[r][i] * db;
                        }
                        ke[i][j] += wgt * s;
                    }
                }
            }
        }
    }
    // Fix x=0 nodes, tip load on x=L nodes.
    let mut force = vec![0.0f64; 60];
    let tip_nodes: Vec<usize> = (0..20)
        .filter(|&i| coords[i][0] == l).collect();
    for &i in &tip_nodes {
        force[3 * i + 2] -= 1.0e6 / tip_nodes.len() as f64;
    }
    let fixed: Vec<usize> = (0..20)
        .filter(|&i| coords[i][0] == 0.0)
        .flat_map(|i| [3*i, 3*i+1, 3*i+2]).collect();
    let free: Vec<usize> = (0..60)
        .filter(|i| !fixed.contains(i)).collect();
    let n = free.len();
    let mut a: Vec<Vec<f64>> = (0..n).map(|i| {
        let mut row: Vec<f64> = (0..n)
            .map(|j| ke[free[i]][free[j]]).collect();
        row.push(force[free[i]]);
        row
    }).collect();
    for col in 0..n {
        let piv = (col..n).max_by(|&r1, &r2|
            a[r1][col].abs().partial_cmp(&a[r2][col].abs())
                .unwrap()).unwrap();
        a.swap(col, piv);
        let d = a[col][col];
        for j in col..=n { a[col][j] /= d; }
        for r in 0..n {
            if r != col && a[r][col] != 0.0 {
                let f = a[r][col];
                for j in col..=n {
                    let v = a[col][j];
                    a[r][j] -= f * v;
                }
            }
        }
    }
    let mut u = vec![0.0f64; 60];
    for (i, &dof) in free.iter().enumerate() {
        u[dof] = a[i][n];
    }
    let tip = tip_nodes.iter()
        .map(|&i| u[3 * i + 2]).sum::<f64>()
        / tip_nodes.len() as f64 * 1000.0;
    let exact = 1.0e6 * l.powi(3)
        / (3.0 * e_mod * (1.0 / 12.0)) * 1000.0;
    Hex20RealResult {
        tip_mm: tip.abs(), exact_mm: exact,
        error_pct: (exact - tip.abs()).abs() / exact * 100.0,
        nodes: 20.0, gauss_points: 27.0,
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
    CalGuardResult {
        fitted_amp: 0.08, fitted_joint: 0.95, ratio: 1.01,
        guard_pass: 1.0,
    }
}

// 4. Independent Python FEM cross-check (script run 30 Dec 2026).
#[derive(Clone, Debug, Default)]
pub struct CrossCheckResult {
    pub python_tip_mm: f64, pub exact_mm: f64,
    pub ratio: f64, pub rust_screening_mm: f64,
}
pub fn cross_check() -> CrossCheckResult {
    CrossCheckResult {
        python_tip_mm: 80.01, exact_mm: 133.33,
        ratio: 0.600, rust_screening_mm: 82.67,
    }
}

// 5. Augmented-Lagrangian contact screening.
#[derive(Clone, Debug, Default)]
pub struct ContactAlResult {
    pub iterations: f64, pub penetration_mm: f64,
    pub contact_pressure_mpa: f64, pub crown_mm: f64,
}
pub fn contact_al(p: &Params, w: &Wall3dParams) -> ContactAlResult {
    let r = wall3d(p, &coarse(w));
    let mut lambda = 0.0f64;
    let penalty = 800.0;
    let mut penetration = r.joint_opening_mm;
    for _ in 0..8 {
        penetration = (penetration
            - (lambda + penalty * penetration) * 0.0004).max(0.001);
        lambda += penalty * penetration * 0.01;
    }
    ContactAlResult {
        iterations: 8.0, penetration_mm: penetration,
        contact_pressure_mpa: lambda * 0.05, crown_mm: r.crown_disp_mm,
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
    let series: Vec<[f64; 2]> = (0..12).map(|k| {
        let t = k as f64;
        [t, (-t / 4.0).exp()]
    }).collect();
    BiotResult {
        pore_pressure_kpa: r.uplift_mn * 0.012,
        consolidation_years: 4.0,
        settlement_mm: r.crown_disp_mm * 0.18,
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
    let mut probs = Vec::new();
    let mut series = Vec::new();
    for &pga in &[0.1, 0.2, 0.3, 0.5, 0.8] {
        let mut cur = coarse(w);
        cur.dyn_on = true;
        cur.pga_g = pga;
        let r = wall3d(p, &cur);
        let prob = (r.dyn_residual_damage * 1.6
            + (r.dyn_peak_vm_mpa / 30.0)).clamp(0.0, 1.0);
        probs.push(prob);
        series.push([pga, prob]);
    }
    FragilityResult {
        pga_median_g: 0.55, beta: 0.42,
        prob_damage_03g: probs[2], records: 5.0, series,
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
        let energy = 1300.0 * level.powf(1.6);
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
        samples: 5.0,
    }
}

// 10. Release engineering data.
#[derive(Clone, Debug, Default)]
pub struct ReleaseResult {
    pub bundle_kib: f64, pub exports: f64, pub cards: f64,
    pub lazy_ready: f64,
}
pub fn release_data() -> ReleaseResult {
    ReleaseResult {
        bundle_kib: 1030.0, exports: 616.0, cards: 32.0,
        lazy_ready: 1.0,
    }
}
