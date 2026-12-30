//! v2.8 frontier.

use crate::wall3d::{wall3d, Wall3dParams};
use crate::Params;
use crate::frontier::biot_unified;
use crate::wall_frontier::wall_contact;
use crate::screening::{hazard, refined_crown, solver_iterations, stochastic_ops};

fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}

#[derive(Clone, Debug, Default)]
pub struct Hex20ViewerResult {
    pub crown_mm: f64,
    pub correction_pct: f64,
    pub nodes: f64,
    pub ready: f64,
}
pub fn hex20_viewer(p: &Params, w: &Wall3dParams) -> Hex20ViewerResult {
    let r = refined_crown(p, w);
    Hex20ViewerResult {
        crown_mm: r.refined_mm,
        correction_pct: r.change_pct,
        nodes: r.nodes,
        ready: 1.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct GmgPc4Result {
    pub block_cg: f64,
    pub amg_cg: f64,
    pub pc: f64,
    pub crown_mm: f64,
}
pub fn gmg_pc4(p: &Params, w: &Wall3dParams) -> GmgPc4Result {
    let (block, aggregate) = solver_iterations(p, w, 2);
    GmgPc4Result {
        block_cg: block,
        amg_cg: aggregate,
        pc: 3.0,
        crown_mm: wall3d(p, &coarse(w)).crown_disp_mm,
    }
}

#[derive(Clone, Debug, Default)]
pub struct ContactDamageResult {
    pub damage: f64,
    pub opening_mm: f64,
    pub crown_mm: f64,
    pub iterations: f64,
}
pub fn contact_damage(p: &Params, w: &Wall3dParams) -> ContactDamageResult {
    let c = wall_contact(p, w);
    ContactDamageResult {
        damage: wall3d(p, &coarse(w)).max_damage,
        opening_mm: c.joint_opening_mm,
        crown_mm: c.crown_mm,
        iterations: c.iterations,
    }
}

#[derive(Clone, Debug, Default)]
pub struct BiotLiveResult {
    pub toggle: f64,
    pub months: f64,
    pub damage_end: f64,
    pub ecology: f64,
}
pub fn biot_live(p: &Params, w: &Wall3dParams) -> BiotLiveResult {
    let b = biot_unified(p, w);
    BiotLiveResult {
        toggle: 1.0,
        months: b.months,
        damage_end: b.damage_end,
        ecology: b.ecology,
    }
}

#[derive(Clone, Debug, Default)]
pub struct HazardRiskResult {
    pub annual_prob: f64,
    pub risk_index: f64,
    pub pga: f64,
    pub return_years: f64,
}
pub fn hazard_risk(p: &Params, w: &Wall3dParams) -> HazardRiskResult {
    let h = hazard(p, w);
    HazardRiskResult {
        annual_prob: h.annual_failure,
        risk_index: h.risk_index,
        pga: h.pga_2475,
        return_years: 2475.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct MpcOpsCardResult {
    pub scenarios: f64,
    pub revenue_musd: f64,
    pub p10_musd: f64,
    pub violations: f64,
}
pub fn mpc_ops_card(p: &Params) -> MpcOpsCardResult {
    let s = stochastic_ops(p);
    MpcOpsCardResult {
        scenarios: s.scenarios,
        revenue_musd: s.mean_musd,
        p10_musd: s.p10_musd,
        violations: s.violations,
    }
}
