use dam_core::*;
fn main() {
    let h = real_dataset_holdout(72);
    println!("holdout train {} test {} mean {:.1} eta {:.3} frac {:.3} trainMAPE {:.2} testMAPE {:.2} rmse {:.1} bias {:.2} cov10 {:.2} baseline {:.2}",
        h.train_months, h.test_months, h.mean_generation_gwh,
        h.fitted_efficiency, h.fitted_release_fraction,
        h.train_mape_pct, h.test_mape_pct, h.test_rmse_gwh,
        h.test_bias_pct, h.test_coverage_10pct,
        h.baseline_test_mape_pct);
    for mask in [1u32, 3, 5, 9, 15] {
        let j = joint_calibration(mask, 1.0);
        println!("mask {} eta {:.4}±{:.4} frac {:.4}±{:.4} tail {:.2}±{:.2} avail {:.4}±{:.4} corr {:.3} ident {:.3} genonly {:.3} dopt {} gain {:.3} ppc {:.3} rmse {:.1} storageRMSE {:.0} scores {:?}",
            mask, j.efficiency_mean, j.efficiency_sd,
            j.release_fraction_mean, j.release_fraction_sd,
            j.tailwater_offset_mean_ft, j.tailwater_offset_sd_ft,
            j.availability_mean, j.availability_sd,
            j.efficiency_release_correlation, j.identifiability,
            j.generation_only_identifiability,
            j.d_optimal_sensor_mask, j.d_optimal_gain,
            j.posterior_predictive_p, j.residual_rmse_gwh,
            j.storage_balance_rmse_af, j.sensor_scores);
    }
}
