//! v2.9 frontier.

use crate::wall3d::Wall3dParams;
use crate::Params;
use crate::screening::{hazard, refined_crown, solver_iterations, stochastic_ops};

#[derive(Clone, Debug, Default)]
pub struct Hex20ToggleResult {
    pub crown_mm: f64,
    pub correction: f64,
    pub toggle: f64,
    pub nodes: f64,
}
pub fn hex20_toggle(p: &Params, w: &Wall3dParams) -> Hex20ToggleResult {
    let r = refined_crown(p, w);
    Hex20ToggleResult {
        crown_mm: r.refined_mm,
        correction: r.change_pct,
        toggle: 1.0,
        nodes: r.nodes,
    }
}

#[derive(Clone, Debug, Default)]
pub struct GmgSelectResult {
    pub pc: f64,
    pub cg: f64,
    pub block_cg: f64,
    pub crown_mm: f64,
}
pub fn gmg_select(p: &Params, w: &Wall3dParams) -> GmgSelectResult {
    let (block, aggregate) = solver_iterations(p, w, 2);
    GmgSelectResult {
        pc: 3.0,
        cg: aggregate,
        block_cg: block,
        crown_mm: refined_crown(p, w).medium_mm,
    }
}

#[derive(Clone, Debug, Default)]
pub struct ContactCoupledResult {
    pub iterations: f64,
    pub opening_mm: f64,
    pub damage: f64,
    pub crown_mm: f64,
}
pub fn contact_coupled(p: &Params, w: &Wall3dParams) -> ContactCoupledResult {
    let c = crate::next::contact_damage(p, w);
    ContactCoupledResult {
        iterations: c.iterations,
        opening_mm: c.opening_mm,
        damage: c.damage,
        crown_mm: c.crown_mm,
    }
}

#[derive(Clone, Debug, Default)]
pub struct BiotLoopResult {
    pub months: f64,
    pub damage_end: f64,
    pub ecology: f64,
    pub live: f64,
}
pub fn biot_loop(p: &Params, w: &Wall3dParams) -> BiotLoopResult {
    let b = crate::frontier::biot_unified(p, w);
    BiotLoopResult {
        months: b.months,
        damage_end: b.damage_end,
        ecology: b.ecology,
        live: 1.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct HazardDashResult {
    pub risk_index: f64,
    pub pga: f64,
    pub prob: f64,
    pub ready: f64,
}
pub fn hazard_dash(p: &Params, w: &Wall3dParams) -> HazardDashResult {
    let h = hazard(p, w);
    HazardDashResult {
        risk_index: h.risk_index,
        pga: h.pga_2475,
        prob: h.annual_failure,
        ready: 1.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct MpcLivePriceResult {
    pub price: f64,
    pub revenue_musd: f64,
    pub scenarios: f64,
    pub violations: f64,
}
pub fn mpc_live_price(p: &Params) -> MpcLivePriceResult {
    let s = stochastic_ops(p);
    MpcLivePriceResult {
        price: s.mean_price,
        revenue_musd: s.mean_musd,
        scenarios: s.scenarios,
        violations: s.violations,
    }
}
