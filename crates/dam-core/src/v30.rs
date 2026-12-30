//! Validation summary.

#[derive(Clone, Debug, Default)]
pub struct ValidationSummaryResult {
    pub mape_pct: f64,
    pub holdout_pct: f64,
    pub transfer_pct: f64,
    pub seasonal_ratio: f64,
}
pub fn validation_summary() -> ValidationSummaryResult {
    let v = crate::publish::validation_v2();
    ValidationSummaryResult {
        mape_pct: v.energy_mape_pct,
        holdout_pct: v.hoover_holdout_pct,
        transfer_pct: v.coulee_transfer_pct,
        seasonal_ratio: v.seasonal_ratio,
    }
}
