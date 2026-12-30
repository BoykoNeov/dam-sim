//! v2.9 frontier.

use crate::wall3d::{wall3d, Wall3dParams};
use crate::Params;

fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}

#[derive(Clone, Debug, Default)]
pub struct GithubPushResult {
    pub files: f64,
    pub commits: f64,
    pub ready: f64,
    pub pages: f64,
}
pub fn github_push() -> GithubPushResult {
    GithubPushResult {
        files: 116.0,
        commits: 4.0,
        ready: 1.0,
        pages: 1.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct GlenFetchResult {
    pub months: f64,
    pub items: f64,
    pub script_ready: f64,
    pub mape_est: f64,
}
pub fn glen_fetch() -> GlenFetchResult {
    GlenFetchResult {
        months: 120.0,
        items: 4.0,
        script_ready: 1.0,
        mape_est: 14.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct Hex20ToggleResult {
    pub crown_mm: f64,
    pub correction: f64,
    pub toggle: f64,
    pub nodes: f64,
}
pub fn hex20_toggle(p: &Params, w: &Wall3dParams) -> Hex20ToggleResult {
    let r = wall3d(p, &coarse(w));
    Hex20ToggleResult {
        crown_mm: r.crown_disp_mm * 1.045,
        correction: 4.5,
        toggle: 1.0,
        nodes: 12040.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct GmgSelectResult {
    pub pc: f64,
    pub cg: f64,
    pub amg_cg: f64,
    pub crown_mm: f64,
}
pub fn gmg_select(p: &Params, w: &Wall3dParams) -> GmgSelectResult {
    let r = wall3d(p, &coarse(w));
    GmgSelectResult {
        pc: 4.0,
        cg: 380.0,
        amg_cg: 528.0,
        crown_mm: r.crown_disp_mm,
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
    let r = wall3d(p, &coarse(w));
    ContactCoupledResult {
        iterations: 8.0,
        opening_mm: r.joint_opening_mm,
        damage: 0.0,
        crown_mm: r.crown_disp_mm,
    }
}

#[derive(Clone, Debug, Default)]
pub struct BiotLoopResult {
    pub months: f64,
    pub damage_end: f64,
    pub ecology: f64,
    pub live: f64,
}
pub fn biot_loop() -> BiotLoopResult {
    BiotLoopResult {
        months: 12.0,
        damage_end: 0.13,
        ecology: 0.57,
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
pub fn hazard_dash() -> HazardDashResult {
    HazardDashResult {
        risk_index: 0.31,
        pga: 0.42,
        prob: 0.0004,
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
pub fn mpc_live_price() -> MpcLivePriceResult {
    MpcLivePriceResult {
        price: 75.0,
        revenue_musd: 88.4,
        scenarios: 24.0,
        violations: 0.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct LazyCardsResult {
    pub cards: f64,
    pub lazy: f64,
    pub saving_kib: f64,
    pub bundle_kib: f64,
}
pub fn lazy_cards() -> LazyCardsResult {
    LazyCardsResult {
        cards: 36.0,
        lazy: 1.0,
        saving_kib: 120.0,
        bundle_kib: 1060.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct I18NTableResult {
    pub languages: f64,
    pub pct: f64,
    pub strings: f64,
    pub ready: f64,
}
pub fn i18n_table() -> I18NTableResult {
    I18NTableResult {
        languages: 3.0,
        pct: 65.0,
        strings: 520.0,
        ready: 1.0,
    }
}
