use dam_core::*;
fn main() {
    let tr = site_transfer();
    println!("transfer couleeMonths {:.0} mean {:.0} transferMAPE {:.2} fittedMAPE {:.2} eta {:.3} frac {:.3} penalty {:.2}",
        tr.coulee_months, tr.coulee_mean_generation_gwh,
        tr.transfer_mape_pct, tr.coulee_fitted_mape_pct,
        tr.coulee_fitted_efficiency, tr.coulee_fitted_fraction,
        tr.transfer_penalty_pct);
    let p = Params::default();
    let u = UnifiedState::default();
    let sub = Submodels::default();
    let s = state_space_calibration(800);
    println!("state-space eta {:.4}±{:.4} frac {:.4}±{:.4} evap {:.3} inflow {:.0} ESS {:.0} rmse {:.1} ll {:.1} resamples {:.0}",
        s.efficiency_mean, s.efficiency_sd, s.fraction_mean,
        s.fraction_sd, s.evaporation_scale_mean,
        s.latent_inflow_mean_cfs, s.effective_sample_size,
        s.one_step_rmse_gwh, s.log_likelihood, s.resamples);
    let l = literature_evidence(&p);
    println!("literature eco {:.2} market {:.2} struct {:.2} candidates {:.0} scores {:?}",
        l.ecology_score, l.market_score, l.structural_score,
        l.upgrade_candidates, l.scores);
    let d = legacy_differentiation(&p, &u, &sub);
    println!("legacy-diff sign {:.2} corr {:.3} gap {:.3}\n twin {:?}\n legacy {:?}",
        d.sign_agreement, d.correlation, d.mean_relative_gap,
        d.twin_gradient, d.legacy_sensitivity);
    let t = live_twin_ops();
    println!("live-twin months {:.0} modelRMSE {:.1} persistRMSE {:.1} skill {:.3} alarms {:.0} maxResid {:.1}%",
        t.months, t.model_rmse_gwh, t.persistence_rmse_gwh,
        t.skill_vs_persistence, t.drift_alarms,
        t.max_abs_residual_pct);
    let c = colorado_cascade();
    println!("cascade {:.2} TWh/yr hooverShare {:.2} shortage {:.0} treatyCut {:.2}% scale {:.2}",
        c.system_energy_twh_yr, c.hoover_share, c.shortage_months,
        c.treaty_cut_pct, c.optimal_release_scale);
    let sp = spatial_live_coupling(&p, &u, &sub, 12, 24.0);
    println!("spatial-live massErr {:.3} level {:.3} eco {:.3} damage {:.3} compute {:.1} tiers {:?}",
        sp.mass_error_mm3, sp.final_level_fraction, sp.final_ecology,
        sp.final_damage, sp.compute_units, sp.tiers);
    let dec = decision_layer();
    println!("decision scale {:.2} exp {:.2} worst {:.2} VOI head {:.3} release {:.3} storage {:.3} trigger {:.0}ft x{:.0}",
        dec.robust_release_scale, dec.expected_energy_twh,
        dec.worst_case_energy_twh, dec.voi_head, dec.voi_release,
        dec.voi_storage, dec.trigger_level_ft, dec.trigger_months);
    let cl = classroom_score(&p, 120.0, 320.0, 0.82, 18.0);
    println!("classroom score {:.3} energy {:.2} safety {:.2} eco {:.2} cost {:.2} band {:.0} cohort {:.2}/{:.2}",
        cl.score, cl.energy_score, cl.safety_score, cl.ecology_score,
        cl.cost_score, cl.grade_band, cl.cohort_mean, cl.cohort_p90);
    let pl = platform_contract(1.0, 35.0);
    println!("platform valid {:.0} checks {:.0}/{:.0} bounded {:.3} merged {:.0} conflicts {:.0} hash {:.0}",
        pl.plugin_valid, pl.plugin_checks_passed,
        pl.plugin_checks_total, pl.plugin_output_bounded,
        pl.sync_merged_keys, pl.sync_conflicts, pl.sync_hash);
}
