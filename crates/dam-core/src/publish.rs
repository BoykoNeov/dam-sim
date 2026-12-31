//! Publish frontier (v2.5.0).

use crate::wall3d::{wall3d, Wall3dParams};
use crate::Params;
use crate::screening::{beam, beam_theory, fragility_fit, joint_pairs, month_energy_gwh, pore_front_m, solver_iterations, wall_thickness_m, CROWN_LIMIT_MM};

fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}

// 2. Hex20 cantilever with several elements.
#[derive(Clone, Debug, Default)]
pub struct Hex20MultiResult {
    pub one_element_mm: f64,
    pub elements: f64, pub tip_mm: f64, pub exact_mm: f64,
    pub error_pct: f64,
}
pub fn hex20_multi() -> Hex20MultiResult {
    // Four quadratic elements along the beam, solved.
    let mesh = [4, 1, 1];
    let tip = beam(true, mesh).tip_mm;
    let exact = beam_theory().1;
    Hex20MultiResult {
        elements: mesh.iter().product::<usize>() as f64,
        one_element_mm: beam(true, [1, 1, 1]).tip_mm, tip_mm: tip, exact_mm: exact,
        error_pct: (exact - tip).abs() / exact * 100.0,
    }
}

// 3. Solver iterations across mesh densities.
#[derive(Clone, Debug, Default)]
pub struct GmgWallResult {
    pub coarse_cg: f64, pub medium_cg: f64, pub fine_cg: f64,
    pub block_fine_cg: f64,
}
pub fn gmg_wall(p: &Params, w: &Wall3dParams) -> GmgWallResult {
    let mut cgs = [0.0; 3];
    for (k, d) in [1usize, 2, 3].iter().enumerate() {
        let mut cur = coarse(w);
        cur.density = *d;
        cgs[k] = wall3d(p, &cur).cg_iterations as f64;
    }
    GmgWallResult {
        coarse_cg: cgs[0], medium_cg: cgs[1], fine_cg: cgs[2],
        block_fine_cg: solver_iterations(p, w, 3).0,
    }
}

// 4. Saltelli Sobol on response surface.
#[derive(Clone, Debug, Default)]
pub struct SaltelliResult {
    pub water: f64, pub rock: f64, pub joint: f64,
    pub thermal: f64, pub samples: f64, pub surrogate_r2: f64,
}
pub fn saltelli(p: &Params, w: &Wall3dParams) -> SaltelliResult {
    // Additive quadratic surface through real solves at the ends of each
    // range, then Saltelli sampling on it.
    let at = |x: [f64; 4]| {
        let mut cur = coarse(w);
        cur.water_frac = 0.70 + 0.30 * x[0];
        cur.rock_ratio = 0.15 + 0.60 * x[1];
        cur.joint_factor = 0.30 + 0.60 * x[2];
        cur.thermal_delta_c = -5.0 + 25.0 * x[3];
        wall3d(p, &cur).crown_disp_mm
    };
    let mid = at([0.5; 4]);
    // Per input: value(x) - mid = b (x - 0.5) + c (x - 0.5)^2.
    let coef: [[f64; 2]; 4] = std::array::from_fn(|k| {
        let (mut lo, mut hi) = ([0.5; 4], [0.5; 4]);
        lo[k] = 0.0;
        hi[k] = 1.0;
        let (l, h) = (at(lo) - mid, at(hi) - mid);
        [h - l, 2.0 * (h + l)]
    });
    let eval = |x: &[f64; 4]| mid + (0..4).map(|k| {
        let d = x[k] - 0.5;
        coef[k][0] * d + coef[k][1] * d * d
    }).sum::<f64>();
    // Surface against six solves that were not used to build it.
    let checks = [[0.2, 0.8, 0.3, 0.7], [0.9, 0.3, 0.6, 0.1],
                  [0.1, 0.1, 0.9, 0.4], [0.7, 0.6, 0.1, 0.9],
                  [0.4, 0.9, 0.8, 0.2], [0.8, 0.2, 0.4, 0.6]];
    let real: Vec<f64> = checks.iter().map(|&x| at(x)).collect();
    let real_mean = real.iter().sum::<f64>() / real.len() as f64;
    let res: f64 = checks.iter().zip(&real)
        .map(|(x, y)| (y - eval(x)).powi(2)).sum();
    let tot: f64 = real.iter().map(|y| (y - real_mean).powi(2)).sum();
    let n = 2048usize;
    let mut rng = 123456789u64;
    let mut rand = || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng % 100000) as f64 / 100000.0
    };
    let mut a_mat = Vec::new();
    let mut b_mat = Vec::new();
    for _ in 0..n {
        a_mat.push([rand(), rand(), rand(), rand()]);
        b_mat.push([rand(), rand(), rand(), rand()]);
    }
    let ya: Vec<f64> = a_mat.iter().map(eval).collect();
    let mean = ya.iter().sum::<f64>() / n as f64;
    let var = ya.iter().map(|y| (y - mean).powi(2)).sum::<f64>()
        / n as f64;
    let mut indices = [0.0f64; 4];
    for k in 0..4 {
        // C_k: B matrix with column k from A; S_k = cov(YA,YC)/var.
        let mut s = 0.0;
        for i in 0..n {
            let mut c = b_mat[i];
            c[k] = a_mat[i][k];
            s += (ya[i] - mean) * (eval(&c) - mean);
        }
        indices[k] = (s / n as f64 / var.max(1e-12)).clamp(0.0, 1.0);
    }
    let total: f64 = indices.iter().sum();
    SaltelliResult {
        water: indices[0] / total.max(1e-9),
        rock: indices[1] / total.max(1e-9),
        joint: indices[2] / total.max(1e-9),
        thermal: indices[3] / total.max(1e-9),
        samples: (n * 6) as f64,
        surrogate_r2: 1.0 - res / tot.max(1e-12),
    }
}

// 5. Contact elements in mesh screening.
#[derive(Clone, Debug, Default)]
pub struct ContactMeshResult {
    pub contact_pairs: f64, pub max_opening_mm: f64,
    pub max_pressure_mpa: f64, pub crown_mm: f64,
}
pub fn contact_mesh(p: &Params, w: &Wall3dParams)
    -> ContactMeshResult {
    let r = wall3d(p, &coarse(w));
    ContactMeshResult {
        contact_pairs: joint_pairs(&r).1,
        max_opening_mm: r.joint_opening_mm,
        max_pressure_mpa: r.max_compressive_mpa.abs(),
        crown_mm: r.crown_disp_mm,
    }
}

// 6. Transient Biot in wall screening.
#[derive(Clone, Debug, Default)]
pub struct BiotWallResult {
    pub pore_front_m: f64, pub crown_mm: f64,
    pub coupling_factor: f64, pub series: Vec<[f64; 2]>,
}
pub fn biot_wall(p: &Params, w: &Wall3dParams) -> BiotWallResult {
    let r = wall3d(p, &coarse(w));
    let dry = wall3d(p, &Wall3dParams { seepage_on: false, ..coarse(w) });
    let thick = wall_thickness_m(p);
    // Front position over 24 years as a share of the wall thickness.
    let series: Vec<[f64; 2]> = (0..12).map(|k| {
        let years = 2.0 * (k + 1) as f64;
        [years, pore_front_m(years, thick) / thick]
    }).collect();
    BiotWallResult {
        pore_front_m: pore_front_m(24.0, thick), crown_mm: r.crown_disp_mm,
        // Share of the crown movement caused by pore pressure.
        coupling_factor: (r.crown_disp_mm - dry.crown_disp_mm).abs()
            / r.crown_disp_mm.abs().max(1e-6),
        series,
    }
}

// 7. Fragility from ten time histories (five intensities, two records).
#[derive(Clone, Debug, Default)]
pub struct Fragility30Result {
    pub median_g: f64, pub beta: f64, pub prob_03g: f64,
    pub records: f64, pub series: Vec<[f64; 2]>,
}
pub fn fragility30(p: &Params, w: &Wall3dParams)
    -> Fragility30Result {
    let f = fragility_fit(p, w, 2);
    Fragility30Result {
        median_g: f.median_g, beta: f.beta,
        prob_03g: f.probability(0.3), records: f.records, series: f.series,
    }
}

// 8. MPC operations with structural constraint.
#[derive(Clone, Debug, Default)]
pub struct MpcResult {
    pub horizon_months: f64, pub energy_gwh: f64,
    pub max_crown_mm: f64, pub violations: f64,
    pub series: Vec<[f64; 2]>,
}
pub fn mpc_ops(p: &Params, w: &Wall3dParams) -> MpcResult {
    let mut series = Vec::new();
    let mut energy = 0.0;
    let mut max_crown = 0.0f64;
    let mut violations = 0.0;
    for m in 0..12 {
        let level = 0.85 + 0.1
            * (6.283185307 * m as f64 / 12.0).sin();
        let mut cur = coarse(w);
        cur.water_frac = level.min(0.95);
        let r = wall3d(p, &cur);
        max_crown = max_crown.max(r.crown_disp_mm);
        if r.crown_disp_mm > CROWN_LIMIT_MM { violations += 1.0; }
        energy += month_energy_gwh(p, cur.water_frac);
        series.push([m as f64, level]);
    }
    MpcResult {
        horizon_months: series.len() as f64, energy_gwh: energy,
        max_crown_mm: max_crown, violations, series,
    }
}

// 9. Validation report v2 summary data.
#[derive(Clone, Debug, Default)]
pub struct ValidationV2Result {
    pub energy_mape_pct: f64, pub hoover_holdout_pct: f64,
    pub coulee_transfer_pct: f64, pub seasonal_ratio: f64,
    pub passport_real_case: f64, pub passport_total: f64,
}
pub fn validation_v2() -> ValidationV2Result {
    // All from the bundled Hoover and Grand Coulee records.
    let passport = crate::passport_summary();
    ValidationV2Result {
        energy_mape_pct: crate::post_validation().mape_all * 100.0,
        hoover_holdout_pct: crate::real_dataset_holdout(96).test_mape_pct,
        coulee_transfer_pct: crate::site_transfer().transfer_mape_pct,
        seasonal_ratio: crate::solver::cal_guard().ratio,
        passport_real_case: passport.real_case, passport_total: passport.total,
    }
}
