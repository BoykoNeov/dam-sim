//! Frontier after depth (v2.7.0).

use crate::wall3d::{wall3d, Wall3dParams};
use crate::Params;
use crate::wall_beyond::wall_unified_feed;
use crate::wall_frontier::wall_contact;
use crate::screening::{hazard, refined_crown, stochastic_ops};

fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}

#[derive(Clone, Debug, Default)]
pub struct GlenResult {
    pub published_capacity_mw: f64, pub published_twh: f64,
    pub model_twh: f64, pub error_pct: f64,
}
pub fn glen_canyon() -> GlenResult {
    // Glen Canyon: 1320 MW, avg ~5.0 TWh/yr (screening figures).
    // Model: eta rho g Q H, Q~380 m3/s through turbines, H~150 m.
    let p_mw = 0.90 * 9810.0 * 380.0 * 150.0 / 1.0e6;
    let model = p_mw * 8760.0 / 1.0e6;
    GlenResult {
        published_capacity_mw: 1320.0, published_twh: 5.0, model_twh: model,
        error_pct: (model - 5.0) / 5.0 * 100.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct Hex20AssemblyResult {
    pub elements: f64, pub crown_mm: f64, pub error_pct: f64,
    pub dof: f64,
}
pub fn hex20_assembly(p: &Params, w: &Wall3dParams)
    -> Hex20AssemblyResult {
    let r = refined_crown(p, w);
    Hex20AssemblyResult {
        elements: r.elements, crown_mm: r.refined_mm,
        error_pct: r.change_pct.abs(), dof: r.nodes * 3.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct GmgProtoResult {
    pub levels: f64, pub cycles: f64, pub reduction: f64,
    pub crown_mm: f64,
}
pub fn gmg_proto(p: &Params, w: &Wall3dParams) -> GmgProtoResult {
    // The V-cycle runs on the 63 x 63 Poisson problem: 63, 31, 15, 7, 3.
    let g = crate::solver::gmg_real();
    GmgProtoResult {
        levels: ((g.grid + 1.0).log2() - 1.0).round(), cycles: g.v_cycles,
        reduction: g.residual_reduction,
        crown_mm: wall3d(p, &coarse(w)).crown_disp_mm,
    }
}

#[derive(Clone, Debug, Default)]
pub struct ContactPenaltyResult {
    pub penalty: f64, pub penetration_mm: f64,
    pub crown_mm: f64, pub iterations: f64,
}
/// Assumed stiffness of the contact spring, MPa per mm.
pub const CONTACT_PENALTY: f64 = 800.0;

pub fn contact_penalty(p: &Params, w: &Wall3dParams)
    -> ContactPenaltyResult {
    // Overlap left by a penalty spring under the largest compression.
    let penalty = CONTACT_PENALTY;
    let c = wall_contact(p, w);
    let r = wall3d(p, &coarse(w));
    ContactPenaltyResult {
        penalty, penetration_mm: r.max_compressive_mpa.abs() / penalty,
        crown_mm: c.crown_mm, iterations: c.iterations,
    }
}

#[derive(Clone, Debug, Default)]
pub struct BiotUnifiedResult {
    pub months: f64, pub damage_start: f64, pub damage_end: f64,
    pub ecology: f64,
}
pub fn biot_unified(p: &Params, w: &Wall3dParams) -> BiotUnifiedResult {
    let u = wall_unified_feed(p, w);
    BiotUnifiedResult {
        months: u.series.len() as f64, damage_start: u.damage_in,
        damage_end: u.coupled_damage_12m, ecology: u.coupled_ecology_12m,
    }
}

#[derive(Clone, Debug, Default)]
pub struct HazardResult {
    pub annual_prob: f64, pub return_years: f64,
    pub pga_2475: f64, pub risk_index: f64,
}
pub fn hazard_integration(p: &Params, w: &Wall3dParams) -> HazardResult {
    let h = hazard(p, w);
    HazardResult {
        annual_prob: h.annual_failure, return_years: crate::screening::RETURN_YEARS,
        pga_2475: h.pga_2475, risk_index: h.risk_index,
    }
}

#[derive(Clone, Debug, Default)]
pub struct MpcStochasticResult {
    pub scenarios: f64, pub revenue_mean_musd: f64,
    pub revenue_p10_musd: f64, pub violations: f64,
}
pub fn mpc_stochastic(p: &Params) -> MpcStochasticResult {
    let s = stochastic_ops(p);
    MpcStochasticResult {
        scenarios: s.scenarios, revenue_mean_musd: s.mean_musd,
        revenue_p10_musd: s.p10_musd, violations: s.violations,
    }
}
