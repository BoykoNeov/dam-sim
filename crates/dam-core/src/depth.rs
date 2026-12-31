//! Depth frontier (v2.6.0).

use crate::wall3d::{wall3d, Wall3dParams};
use crate::Params;
use crate::screening::{fragility_fit, joint_pairs, month_energy_gwh, pore_degree, pore_front_m, refined_crown, solver_iterations, wall_thickness_m, CROWN_LIMIT_MM};

fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}

#[derive(Clone, Debug, Default)]
pub struct Hex20WallResult {
    pub crown_medium_mm: f64, pub crown_refined_mm: f64,
    pub correction_pct: f64, pub nodes: f64,
}
pub fn hex20_wall_mesh(p: &Params, w: &Wall3dParams)
    -> Hex20WallResult {
    let r = refined_crown(p, w);
    Hex20WallResult {
        crown_medium_mm: r.medium_mm,
        crown_refined_mm: r.refined_mm,
        correction_pct: r.change_pct,
        nodes: r.nodes,
    }
}

#[derive(Clone, Debug, Default)]
pub struct GmgSolverResult {
    pub block_cg: f64, pub amg_cg: f64,
    pub crown_mm: f64,
}
pub fn gmg_solver(p: &Params, w: &Wall3dParams) -> GmgSolverResult {
    let (block, aggregate) = solver_iterations(p, w, 2);
    GmgSolverResult {
        block_cg: block, amg_cg: aggregate,
        crown_mm: wall3d(p, &coarse(w)).crown_disp_mm,
    }
}

#[derive(Clone, Debug, Default)]
pub struct SaltelliRealResult {
    pub water_share: f64, pub joint_share: f64,
    pub solves: f64, pub crown_base_mm: f64,
}
pub fn saltelli_real(p: &Params, w: &Wall3dParams)
    -> SaltelliRealResult {
    // One input changed at a time, one coarse solve each.
    let (water, joint) = ([0.8, 0.9, 1.0], [0.35, 0.75, 0.95]);
    let base = wall3d(p, &coarse(w)).crown_disp_mm;
    let mut water_eff = 0.0;
    let mut joint_eff = 0.0;
    for &lvl in &water {
        let mut cur = coarse(w);
        cur.water_frac = lvl;
        water_eff += (wall3d(p, &cur).crown_disp_mm - base).abs();
    }
    for &j in &joint {
        let mut cur = coarse(w);
        cur.joint_factor = j;
        joint_eff += (wall3d(p, &cur).crown_disp_mm - base).abs();
    }
    let total = water_eff + joint_eff;
    SaltelliRealResult {
        water_share: water_eff / total.max(1e-9),
        joint_share: joint_eff / total.max(1e-9),
        solves: (1 + water.len() + joint.len()) as f64, crown_base_mm: base,
    }
}

#[derive(Clone, Debug, Default)]
pub struct ContactGeomResult {
    pub joints: f64, pub pairs: f64, pub max_opening_mm: f64,
    pub mean_pressure_mpa: f64,
}
pub fn contact_geom(p: &Params, w: &Wall3dParams)
    -> ContactGeomResult {
    let r = wall3d(p, &coarse(w));
    let (joints, pairs) = joint_pairs(&r);
    ContactGeomResult {
        joints, pairs,
        max_opening_mm: r.joint_opening_mm,
        // Abutment thrust spread over the two contact faces.
        mean_pressure_mpa: r.abutment_mn.abs()
            / (2.0 * p.height_m * 0.5 * (wall_thickness_m(p) + p.crest_width_m)),
    }
}

#[derive(Clone, Debug, Default)]
pub struct BiotTransientResult {
    pub steps: f64, pub crown_start_mm: f64,
    pub crown_end_mm: f64, pub pore_front_m: f64,
    pub series: Vec<[f64; 2]>,
}
pub fn biot_transient(p: &Params, w: &Wall3dParams)
    -> BiotTransientResult {
    // Crown movement between a wall without and with pore pressure, following
    // the diffusion of pressure from the upstream face over 24 years.
    let solve = |on| wall3d(p, &Wall3dParams { seepage_on: on, ..coarse(w) })
        .crown_disp_mm;
    let (dry, wet) = (solve(false), solve(true));
    let thick = wall_thickness_m(p);
    let series: Vec<[f64; 2]> = (0..12).map(|k| {
        let years = 2.0 * (k + 1) as f64;
        [years, dry + (wet - dry) * pore_degree(years, thick)]
    }).collect();
    BiotTransientResult {
        steps: series.len() as f64, crown_start_mm: dry,
        crown_end_mm: series[11][1],
        pore_front_m: pore_front_m(24.0, thick), series,
    }
}

#[derive(Clone, Debug, Default)]
pub struct FragilityTreeResult {
    pub branches: f64, pub median_low_g: f64,
    pub median_high_g: f64, pub prob_03g_range: f64,
}
pub fn fragility_tree(p: &Params, w: &Wall3dParams) -> FragilityTreeResult {
    // Nine branches: three concrete strengths by three damping ratios.
    let mut f = Vec::new();
    for damping in [0.7, 1.0, 1.4] {
        let mut cur = w.clone();
        cur.damping_ratio = w.damping_ratio * damping;
        let base = fragility_fit(p, &cur, 1);
        for strength in [0.85, 1.0, 1.15] {
            let median = base.median_for(p, strength);
            f.push((median, crate::screening::normal_cdf(
                (0.3 / median).ln() / base.beta)));
        }
    }
    let span = |g: fn(&(f64, f64)) -> f64| (
        f.iter().map(g).fold(f64::MAX, f64::min),
        f.iter().map(g).fold(f64::MIN, f64::max));
    let (low, high) = span(|b| b.0);
    let (plo, phi) = span(|b| b.1);
    FragilityTreeResult {
        branches: f.len() as f64, median_low_g: low, median_high_g: high,
        prob_03g_range: phi - plo,
    }
}

#[derive(Clone, Debug, Default)]
pub struct MpcPriceResult {
    pub revenue_musd: f64, pub energy_gwh: f64,
    pub max_crown_mm: f64, pub violations: f64,
    pub series: Vec<[f64; 2]>,
}
pub fn mpc_price(p: &Params, w: &Wall3dParams) -> MpcPriceResult {
    let mut series = Vec::new();
    let mut revenue = 0.0;
    let mut energy = 0.0;
    let mut max_crown = 0.0f64;
    let mut violations = 0.0;
    for m in 0..12 {
        let price = p.price_per_mwh * (1.0 + 0.47
            * (6.283185307 * (m as f64 - 2.0) / 12.0).sin());
        let level = if price > 1.13 * p.price_per_mwh { 0.95 } else { 0.82 };
        let mut cur = coarse(w);
        cur.water_frac = level;
        let r = wall3d(p, &cur);
        max_crown = max_crown.max(r.crown_disp_mm);
        if r.crown_disp_mm > CROWN_LIMIT_MM { violations += 1.0; }
        let e = month_energy_gwh(p, level);
        energy += e;
        revenue += e * price / 1000.0;
        series.push([m as f64, price]);
    }
    MpcPriceResult {
        revenue_musd: revenue, energy_gwh: energy,
        max_crown_mm: max_crown, violations, series,
    }
}

#[derive(Clone, Debug, Default)]
pub struct ValidationV3Result {
    pub sites: f64, pub energy_mape_pct: f64,
   
}
pub fn validation_v3() -> ValidationV3Result {
    let plants = crate::post_validation();
    ValidationV3Result {
        sites: plants.plants,
        energy_mape_pct: plants.mape_all * 100.0,
    }
}
