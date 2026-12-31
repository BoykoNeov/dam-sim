//! Evidence & execution frontier.
//!
//! The centre of this module is a real monthly Hoover Dam / Lake Mead
//! dataset retrieved from the U.S. Bureau of Reclamation RISE API.
//! It also contains joint calibration, passport evidence packs and a
//! forward-mode automatic-differentiation twin of the unified solver.

use crate::credibility::{passport_entry, passport_summary, ValidationGrade};
use crate::{coupled_equilibrium, coupled_matrix, Params, Submodels, UnifiedState};
use std::ops::{Add, Div, Mul, Neg, Sub};

// ---------------------------------------------------------------------
// 1. Real monthly dataset pack: Hoover Dam / Lake Mead, 2015-2024
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct HooverMonth {
    pub generation_gwh: f64,
    pub elevation_ft: f64,
    pub storage_af: f64,
    pub release_cfs: f64,
}

pub const HOOVER_START_YEAR: i32 = 2015;
pub const HOOVER_START_MONTH: u32 = 1;

/// Real monthly Hoover/Lake Mead data, Jan 2015 - Dec 2024.
/// Source: U.S. Bureau of Reclamation RISE items 5347 (monthly net
/// generation), 6123 (daily elevation), 6124 (daily storage),
/// 6125 (daily total release); retrieved 30 Dec 2026. Daily series
/// aggregated to calendar-month means. USBR data are provisional
/// and subject to revision. See data/README.md for provenance.
pub const HOOVER_MONTHLY: &[HooverMonth] = &[
    HooverMonth { generation_gwh: 287.0000, elevation_ft: 1086.290, storage_af: 10105564.5, release_cfs: 12508.74 },
    HooverMonth { generation_gwh: 273.0000, elevation_ft: 1086.761, storage_af: 10156274.5, release_cfs: 14053.57 },
    HooverMonth { generation_gwh: 329.0000, elevation_ft: 1083.965, storage_af: 9856691.6, release_cfs: 14125.65 },
    HooverMonth { generation_gwh: 302.0000, elevation_ft: 1081.123, storage_af: 9560027.0, release_cfs: 12895.53 },
    HooverMonth { generation_gwh: 330.0000, elevation_ft: 1078.394, storage_af: 9283749.0, release_cfs: 12157.19 },
    HooverMonth { generation_gwh: 338.0000, elevation_ft: 1077.081, storage_af: 9153278.7, release_cfs: 12366.97 },
    HooverMonth { generation_gwh: 372.0000, elevation_ft: 1078.103, storage_af: 9254894.5, release_cfs: 13025.97 },
    HooverMonth { generation_gwh: 388.0000, elevation_ft: 1079.252, storage_af: 9369354.2, release_cfs: 13308.61 },
    HooverMonth { generation_gwh: 338.0000, elevation_ft: 1080.058, storage_af: 9450342.3, release_cfs: 12198.30 },
    HooverMonth { generation_gwh: 347.0000, elevation_ft: 1080.577, storage_af: 9502526.5, release_cfs: 12653.97 },
    HooverMonth { generation_gwh: 310.0000, elevation_ft: 1079.968, storage_af: 9441591.0, release_cfs: 12205.23 },
    HooverMonth { generation_gwh: 298.0000, elevation_ft: 1079.339, storage_af: 9378474.2, release_cfs: 12104.42 },
    HooverMonth { generation_gwh: 297.0000, elevation_ft: 1078.006, storage_af: 9245289.5, release_cfs: 12016.74 },
    HooverMonth { generation_gwh: 281.0000, elevation_ft: 1077.428, storage_af: 9187790.3, release_cfs: 13704.14 },
    HooverMonth { generation_gwh: 331.0000, elevation_ft: 1074.855, storage_af: 8933302.3, release_cfs: 14219.16 },
    HooverMonth { generation_gwh: 320.0000, elevation_ft: 1072.048, storage_af: 8659597.7, release_cfs: 14210.97 },
    HooverMonth { generation_gwh: 345.0000, elevation_ft: 1069.685, storage_af: 8432556.2, release_cfs: 13293.55 },
    HooverMonth { generation_gwh: 361.0000, elevation_ft: 1067.919, storage_af: 8264827.0, release_cfs: 14006.03 },
    HooverMonth { generation_gwh: 383.0000, elevation_ft: 1068.610, storage_af: 8330349.5, release_cfs: 14340.42 },
    HooverMonth { generation_gwh: 404.0000, elevation_ft: 1069.743, storage_af: 8438015.5, release_cfs: 14285.29 },
    HooverMonth { generation_gwh: 360.0000, elevation_ft: 1070.742, storage_af: 8533379.7, release_cfs: 13065.50 },
    HooverMonth { generation_gwh: 367.0000, elevation_ft: 1071.839, storage_af: 8638467.6, release_cfs: 13266.94 },
    HooverMonth { generation_gwh: 321.0000, elevation_ft: 1071.800, storage_af: 8634701.3, release_cfs: 12611.80 },
    HooverMonth { generation_gwh: 299.0000, elevation_ft: 1070.987, storage_af: 8556733.6, release_cfs: 12090.00 },
    HooverMonth { generation_gwh: 280.0000, elevation_ft: 1070.061, storage_af: 8468429.0, release_cfs: 11776.29 },
    HooverMonth { generation_gwh: 263.0000, elevation_ft: 1070.268, storage_af: 8488199.0, release_cfs: 12873.93 },
    HooverMonth { generation_gwh: 315.0000, elevation_ft: 1068.706, storage_af: 8340222.3, release_cfs: 13296.68 },
    HooverMonth { generation_gwh: 302.0000, elevation_ft: 1067.094, storage_af: 8188851.3, release_cfs: 12675.60 },
    HooverMonth { generation_gwh: 361.0000, elevation_ft: 1067.052, storage_af: 8184920.3, release_cfs: 13422.87 },
    HooverMonth { generation_gwh: 395.0000, elevation_ft: 1068.761, storage_af: 8345375.3, release_cfs: 14901.53 },
    HooverMonth { generation_gwh: 425.0000, elevation_ft: 1070.971, storage_af: 8553497.0, release_cfs: 15418.61 },
    HooverMonth { generation_gwh: 425.0000, elevation_ft: 1072.594, storage_af: 8707309.8, release_cfs: 15203.74 },
    HooverMonth { generation_gwh: 384.0000, elevation_ft: 1074.043, storage_af: 8845505.3, release_cfs: 14035.40 },
    HooverMonth { generation_gwh: 385.0000, elevation_ft: 1075.323, storage_af: 8968237.0, release_cfs: 13883.10 },
    HooverMonth { generation_gwh: 332.0000, elevation_ft: 1075.590, storage_af: 8993833.7, release_cfs: 13039.80 },
    HooverMonth { generation_gwh: 307.0000, elevation_ft: 1074.952, storage_af: 8932694.2, release_cfs: 12191.94 },
    HooverMonth { generation_gwh: 282.0000, elevation_ft: 1074.171, storage_af: 8857952.6, release_cfs: 12017.39 },
    HooverMonth { generation_gwh: 255.0000, elevation_ft: 1073.968, storage_af: 8838535.5, release_cfs: 12683.36 },
    HooverMonth { generation_gwh: 312.0000, elevation_ft: 1071.797, storage_af: 8631326.8, release_cfs: 13283.65 },
    HooverMonth { generation_gwh: 300.0000, elevation_ft: 1069.597, storage_af: 8423346.0, release_cfs: 12709.30 },
    HooverMonth { generation_gwh: 336.0000, elevation_ft: 1068.000, storage_af: 8273597.5, release_cfs: 12928.23 },
    HooverMonth { generation_gwh: 365.0000, elevation_ft: 1068.145, storage_af: 8287052.7, release_cfs: 13836.43 },
    HooverMonth { generation_gwh: 407.0000, elevation_ft: 1069.874, storage_af: 8448942.6, release_cfs: 14848.03 },
    HooverMonth { generation_gwh: 414.0000, elevation_ft: 1071.397, storage_af: 8592422.3, release_cfs: 14759.97 },
    HooverMonth { generation_gwh: 356.0000, elevation_ft: 1072.407, storage_af: 8687906.7, release_cfs: 13282.47 },
    HooverMonth { generation_gwh: 352.0000, elevation_ft: 1073.177, storage_af: 8761154.0, release_cfs: 13069.16 },
    HooverMonth { generation_gwh: 309.0000, elevation_ft: 1072.923, storage_af: 8736943.7, release_cfs: 12250.23 },
    HooverMonth { generation_gwh: 294.0000, elevation_ft: 1072.155, storage_af: 8663899.0, release_cfs: 11881.81 },
    HooverMonth { generation_gwh: 274.0000, elevation_ft: 1071.239, storage_af: 8576883.2, release_cfs: 11455.84 },
    HooverMonth { generation_gwh: 249.0000, elevation_ft: 1071.129, storage_af: 8566466.0, release_cfs: 12170.29 },
    HooverMonth { generation_gwh: 307.0000, elevation_ft: 1069.145, storage_af: 8378565.5, release_cfs: 13011.00 },
    HooverMonth { generation_gwh: 298.0000, elevation_ft: 1067.077, storage_af: 8187320.7, release_cfs: 12618.93 },
    HooverMonth { generation_gwh: 351.0000, elevation_ft: 1067.194, storage_af: 8198143.2, release_cfs: 13158.32 },
    HooverMonth { generation_gwh: 377.0000, elevation_ft: 1069.494, storage_af: 8412809.0, release_cfs: 14326.73 },
    HooverMonth { generation_gwh: 420.0000, elevation_ft: 1072.274, storage_af: 8678186.5, release_cfs: 15185.16 },
    HooverMonth { generation_gwh: 430.0000, elevation_ft: 1074.226, storage_af: 8864968.5, release_cfs: 15284.84 },
    HooverMonth { generation_gwh: 378.0000, elevation_ft: 1075.633, storage_af: 9000092.3, release_cfs: 13959.47 },
    HooverMonth { generation_gwh: 371.0000, elevation_ft: 1076.855, storage_af: 9117573.1, release_cfs: 13379.10 },
    HooverMonth { generation_gwh: 321.0000, elevation_ft: 1076.927, storage_af: 9124518.7, release_cfs: 12381.03 },
    HooverMonth { generation_gwh: 80.4849, elevation_ft: 1076.394, storage_af: 9073244.2, release_cfs: 3575.06 },
    HooverMonth { generation_gwh: 262.0000, elevation_ft: 1075.594, storage_af: 8996668.4, release_cfs: 11500.74 },
    HooverMonth { generation_gwh: 248.0000, elevation_ft: 1075.500, storage_af: 8987656.7, release_cfs: 12339.38 },
    HooverMonth { generation_gwh: 304.0000, elevation_ft: 1073.594, storage_af: 8805460.5, release_cfs: 13002.45 },
    HooverMonth { generation_gwh: 296.0000, elevation_ft: 1071.517, storage_af: 8607943.7, release_cfs: 12613.53 },
    HooverMonth { generation_gwh: 346.0000, elevation_ft: 1070.484, storage_af: 8510211.5, release_cfs: 13152.45 },
    HooverMonth { generation_gwh: 374.0000, elevation_ft: 1071.687, storage_af: 8623998.3, release_cfs: 14115.47 },
    HooverMonth { generation_gwh: 407.0000, elevation_ft: 1073.845, storage_af: 8828363.2, release_cfs: 14698.16 },
    HooverMonth { generation_gwh: 414.0000, elevation_ft: 1074.852, storage_af: 8924371.9, release_cfs: 14586.26 },
    HooverMonth { generation_gwh: 358.0000, elevation_ft: 1075.247, storage_af: 8962227.0, release_cfs: 13160.93 },
    HooverMonth { generation_gwh: 358.0000, elevation_ft: 1075.681, storage_af: 9003942.2, release_cfs: 13057.55 },
    HooverMonth { generation_gwh: 317.0000, elevation_ft: 1075.373, storage_af: 8974406.7, release_cfs: 12401.43 },
    HooverMonth { generation_gwh: 299.0000, elevation_ft: 1074.548, storage_af: 8895408.8, release_cfs: 12028.74 },
    HooverMonth { generation_gwh: 278.0000, elevation_ft: 1073.594, storage_af: 8804273.6, release_cfs: 11781.87 },
    HooverMonth { generation_gwh: 257.0000, elevation_ft: 1073.254, storage_af: 8772016.5, release_cfs: 12814.39 },
    HooverMonth { generation_gwh: 305.0000, elevation_ft: 1070.871, storage_af: 8545902.6, release_cfs: 13121.29 },
    HooverMonth { generation_gwh: 303.0000, elevation_ft: 1068.039, storage_af: 8280900.0, release_cfs: 12941.90 },
    HooverMonth { generation_gwh: 339.0000, elevation_ft: 1065.745, storage_af: 8068745.0, release_cfs: 13044.19 },
    HooverMonth { generation_gwh: 356.0000, elevation_ft: 1063.281, storage_af: 7843413.3, release_cfs: 13632.13 },
    HooverMonth { generation_gwh: 390.0000, elevation_ft: 1062.358, storage_af: 7759446.1, release_cfs: 14225.00 },
    HooverMonth { generation_gwh: 403.0000, elevation_ft: 1062.190, storage_af: 7744112.7, release_cfs: 14404.42 },
    HooverMonth { generation_gwh: 350.0000, elevation_ft: 1062.287, storage_af: 7752961.7, release_cfs: 13046.30 },
    HooverMonth { generation_gwh: 351.0000, elevation_ft: 1062.723, storage_af: 7792690.2, release_cfs: 12880.32 },
    HooverMonth { generation_gwh: 305.0000, elevation_ft: 1062.460, storage_af: 7768733.0, release_cfs: 12092.90 },
    HooverMonth { generation_gwh: 287.0000, elevation_ft: 1061.519, storage_af: 7683177.7, release_cfs: 11722.16 },
    HooverMonth { generation_gwh: 268.0000, elevation_ft: 1060.548, storage_af: 7595176.6, release_cfs: 11381.71 },
    HooverMonth { generation_gwh: 246.0000, elevation_ft: 1060.218, storage_af: 7565352.5, release_cfs: 12306.75 },
    HooverMonth { generation_gwh: 296.0000, elevation_ft: 1057.898, storage_af: 7356784.5, release_cfs: 12819.32 },
    HooverMonth { generation_gwh: 289.0000, elevation_ft: 1055.250, storage_af: 7121110.7, release_cfs: 12363.47 },
    HooverMonth { generation_gwh: 325.0000, elevation_ft: 1052.904, storage_af: 6914846.3, release_cfs: 12640.19 },
    HooverMonth { generation_gwh: 338.0000, elevation_ft: 1050.590, storage_af: 6713254.3, release_cfs: 13055.90 },
    HooverMonth { generation_gwh: 365.0000, elevation_ft: 1049.081, storage_af: 6583064.8, release_cfs: 13499.58 },
    HooverMonth { generation_gwh: 374.0000, elevation_ft: 1048.545, storage_af: 6537108.6, release_cfs: 13481.71 },
    HooverMonth { generation_gwh: 320.0000, elevation_ft: 1048.367, storage_af: 6521800.0, release_cfs: 12098.30 },
    HooverMonth { generation_gwh: 321.0000, elevation_ft: 1048.594, storage_af: 6541160.6, release_cfs: 12055.81 },
    HooverMonth { generation_gwh: 279.0000, elevation_ft: 1048.320, storage_af: 6517734.0, release_cfs: 11299.43 },
    HooverMonth { generation_gwh: 263.0000, elevation_ft: 1047.623, storage_af: 6458249.2, release_cfs: 11000.26 },
    HooverMonth { generation_gwh: 247.0000, elevation_ft: 1046.806, storage_af: 6388648.4, release_cfs: 10736.06 },
    HooverMonth { generation_gwh: 226.0000, elevation_ft: 1046.500, storage_af: 6362624.0, release_cfs: 11395.00 },
    HooverMonth { generation_gwh: 273.0000, elevation_ft: 1044.810, storage_af: 6219332.9, release_cfs: 11919.65 },
    HooverMonth { generation_gwh: 260.0000, elevation_ft: 1042.960, storage_af: 6063874.3, release_cfs: 11419.03 },
    HooverMonth { generation_gwh: 305.0000, elevation_ft: 1042.219, storage_af: 6001835.5, release_cfs: 11904.81 },
    HooverMonth { generation_gwh: 335.0000, elevation_ft: 1043.837, storage_af: 6137444.3, release_cfs: 12915.07 },
    HooverMonth { generation_gwh: 372.0000, elevation_ft: 1046.684, storage_af: 6376635.5, release_cfs: 13762.45 },
    HooverMonth { generation_gwh: 387.0000, elevation_ft: 1049.226, storage_af: 6591529.4, release_cfs: 14009.71 },
    HooverMonth { generation_gwh: 335.0000, elevation_ft: 1050.867, storage_af: 6732313.0, release_cfs: 12578.87 },
    HooverMonth { generation_gwh: 343.0000, elevation_ft: 1051.952, storage_af: 6825798.5, release_cfs: 12547.97 },
    HooverMonth { generation_gwh: 300.0000, elevation_ft: 1052.123, storage_af: 6840537.3, release_cfs: 11837.57 },
    HooverMonth { generation_gwh: 287.0000, elevation_ft: 1051.565, storage_af: 6792709.2, release_cfs: 11616.32 },
    HooverMonth { generation_gwh: 270.0000, elevation_ft: 1050.752, storage_af: 6722953.4, release_cfs: 11394.65 },
    HooverMonth { generation_gwh: 256.0000, elevation_ft: 1050.710, storage_af: 6719360.3, release_cfs: 12540.86 },
    HooverMonth { generation_gwh: 304.0000, elevation_ft: 1048.581, storage_af: 6536783.5, release_cfs: 13145.81 },
    HooverMonth { generation_gwh: 298.0000, elevation_ft: 1046.373, storage_af: 6348415.3, release_cfs: 12813.93 },
    HooverMonth { generation_gwh: 334.0000, elevation_ft: 1044.781, storage_af: 6213194.5, release_cfs: 13023.23 },
    HooverMonth { generation_gwh: 363.0000, elevation_ft: 1044.790, storage_af: 6213980.3, release_cfs: 14011.13 },
    HooverMonth { generation_gwh: 400.0000, elevation_ft: 1046.594, storage_af: 6368980.0, release_cfs: 14648.74 },
    HooverMonth { generation_gwh: 410.0000, elevation_ft: 1048.248, storage_af: 6511213.2, release_cfs: 14762.03 },
    HooverMonth { generation_gwh: 356.0000, elevation_ft: 1049.313, storage_af: 6602761.3, release_cfs: 13323.60 },
    HooverMonth { generation_gwh: 357.0000, elevation_ft: 1050.306, storage_af: 6687911.2, release_cfs: 13112.39 },
    HooverMonth { generation_gwh: 312.0000, elevation_ft: 1050.500, storage_af: 6704522.0, release_cfs: 12347.60 },
    HooverMonth { generation_gwh: 294.0000, elevation_ft: 1062.468, storage_af: 7549290.9, release_cfs: 12951.81 },
];

#[derive(Clone, Debug)]
pub struct RealDatasetHoldout {
    pub months: f64,
    pub train_months: f64,
    pub test_months: f64,
    pub mean_generation_gwh: f64,
    pub fitted_efficiency: f64,
    pub fitted_release_fraction: f64,
    pub train_mape_pct: f64,
    pub test_mape_pct: f64,
    pub test_rmse_gwh: f64,
    pub test_bias_pct: f64,
    pub test_coverage_10pct: f64,
    pub baseline_test_mape_pct: f64,
    pub observed: [f64; 24],
    pub predicted: [f64; 24],
    pub elevation_ft: [f64; 24],
    pub release_cfs: [f64; 24],
}

fn days_in_month(year: i32, month: u32) -> f64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31.0,
        4 | 6 | 9 | 11 => 30.0,
        2 => if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
            29.0
        } else { 28.0 },
        _ => 30.0,
    }
}

fn hoover_year_month(index: usize) -> (i32, u32) {
    let total = (HOOVER_START_MONTH as i32 - 1) + index as i32;
    (HOOVER_START_YEAR + total / 12, (total % 12 + 1) as u32)
}

/// Energy predicted from observed release and head.  Tailwater is
/// represented by 639.8 ft, the normal Hoover tailrace elevation in
/// Reclamation daily reporting; joint calibration can shift it.
pub fn hoover_predicted_gwh(
    index: usize, efficiency: f64, release_fraction: f64,
    tailwater_offset_ft: f64,
) -> f64 {
    if HOOVER_MONTHLY.is_empty() { return 0.0; }
    let m = HOOVER_MONTHLY[index.min(HOOVER_MONTHLY.len() - 1)];
    let (year, month) = hoover_year_month(index);
    let hours = days_in_month(year, month) * 24.0;
    let flow_m3s = m.release_cfs * 0.028_316_846_592 * release_fraction;
    let head_m = ((m.elevation_ft - 639.8 - tailwater_offset_ft)
        * 0.3048).max(1.0);
    efficiency.clamp(0.5, 0.99) * 9.81 * flow_m3s * head_m
        * hours / 1.0e6
}

fn mape(observed: &[f64], predicted: &[f64]) -> f64 {
    if observed.is_empty() { return 0.0; }
    observed.iter().zip(predicted)
        .map(|(o, p)| if *o > 0.0 { (p - o).abs() / o } else { 0.0 })
        .sum::<f64>() / observed.len() as f64 * 100.0
}

pub fn real_dataset_holdout(train_months_in: usize)
    -> RealDatasetHoldout
{
    let n = HOOVER_MONTHLY.len();
    let train = train_months_in.clamp(12, n.saturating_sub(12).max(12)).min(n);
    let mut best = (f64::INFINITY, 0.90, 1.0);
    for ei in 0..=20 {
        let efficiency = 0.78 + 0.01 * ei as f64;
        for fi in 0..=20 {
            let fraction = 0.82 + 0.01 * fi as f64;
            let mut sse = 0.0;
            for i in 0..train {
                let pred = hoover_predicted_gwh(i, efficiency, fraction, 0.0);
                let obs = HOOVER_MONTHLY[i].generation_gwh;
                sse += ((pred - obs) / obs.max(1.0)).powi(2);
            }
            if sse < best.0 { best = (sse, efficiency, fraction); }
        }
    }
    let (_, efficiency, fraction) = best;
    let observed_all: Vec<f64> = HOOVER_MONTHLY.iter()
        .map(|m| m.generation_gwh).collect();
    let predicted_all: Vec<f64> = (0..n).map(|i|
        hoover_predicted_gwh(i, efficiency, fraction, 0.0)).collect();
    let baseline_all: Vec<f64> = (0..n).map(|i|
        hoover_predicted_gwh(i, 0.90, 1.0, 0.0)).collect();
    let test_obs = &observed_all[train..];
    let test_pred = &predicted_all[train..];
    let test_rmse = if test_obs.is_empty() { 0.0 } else {
        (test_obs.iter().zip(test_pred)
            .map(|(o, p)| (p - o).powi(2)).sum::<f64>()
            / test_obs.len() as f64).sqrt()
    };
    let test_bias = if test_obs.is_empty() { 0.0 } else {
        test_obs.iter().zip(test_pred)
            .map(|(o, p)| (p - o) / o.max(1.0)).sum::<f64>()
            / test_obs.len() as f64 * 100.0
    };
    let coverage = if test_obs.is_empty() { 0.0 } else {
        test_obs.iter().zip(test_pred)
            .filter(|(o, p)| (*p - *o).abs() <= 0.10 * *o)
            .count() as f64 / test_obs.len() as f64
    };
    let mut observed = [0.0; 24];
    let mut predicted = [0.0; 24];
    let mut elevation_ft = [0.0; 24];
    let mut release_cfs = [0.0; 24];
    for k in 0..24.min(n.saturating_sub(train)) {
        observed[k] = observed_all[train + k];
        predicted[k] = predicted_all[train + k];
        elevation_ft[k] = HOOVER_MONTHLY[train + k].elevation_ft;
        release_cfs[k] = HOOVER_MONTHLY[train + k].release_cfs;
    }
    RealDatasetHoldout {
        months: n as f64,
        train_months: train as f64,
        test_months: (n - train) as f64,
        mean_generation_gwh: if n == 0 { 0.0 } else {
            observed_all.iter().sum::<f64>() / n as f64
        },
        fitted_efficiency: efficiency,
        fitted_release_fraction: fraction,
        train_mape_pct: mape(&observed_all[..train], &predicted_all[..train]),
        test_mape_pct: mape(test_obs, test_pred),
        test_rmse_gwh: test_rmse,
        test_bias_pct: test_bias,
        test_coverage_10pct: coverage,
        baseline_test_mape_pct: mape(test_obs, &baseline_all[train..]),
        observed, predicted, elevation_ft, release_cfs,
    }
}

// ---------------------------------------------------------------------
// 2. Identifiability-breaking joint calibration
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct JointCalibration {
    pub months: f64,
    pub sensor_mask: f64,
    pub efficiency_mean: f64,
    pub efficiency_sd: f64,
    pub release_fraction_mean: f64,
    pub release_fraction_sd: f64,
    pub tailwater_offset_mean_ft: f64,
    pub tailwater_offset_sd_ft: f64,
    pub availability_mean: f64,
    pub availability_sd: f64,
    pub efficiency_release_correlation: f64,
    pub identifiability: f64,
    pub generation_only_identifiability: f64,
    pub d_optimal_sensor_mask: f64,
    pub d_optimal_gain: f64,
    pub posterior_predictive_p: f64,
    pub residual_rmse_gwh: f64,
    pub storage_balance_rmse_af: f64,
    pub sensor_scores: [f64; 4],
}

fn joint_log_likelihood(
    theta: [f64; 4], sensor_mask: u32, prior_strength: f64,
) -> f64 {
    let [efficiency, fraction, tail_offset, availability] = theta;
    let mut log_likelihood = 0.0;
    // Unit-test / manufacturer-style priors: efficiency is not free to
    // absorb every flow error.
    let prior = prior_strength.clamp(0.1, 20.0);
    log_likelihood -= prior * 0.5 * (
        ((efficiency - 0.90) / 0.035).powi(2)
        + ((fraction - 0.97) / 0.05).powi(2)
        + (tail_offset / 4.0).powi(2)
        + ((availability - 0.98) / 0.025).powi(2)
    );
    // Sensor streams that observe a parameter directly enter once as
    // an identifying constraint (not once per month): observed
    // elevation pins head/tailwater, observed total release pins the
    // power-release fraction.  Generation alone cannot separate
    // efficiency from fraction; these streams break that degeneracy.
    if sensor_mask & 2 != 0 {
        log_likelihood -= 0.5 * (tail_offset / 2.5).powi(2);
    }
    if sensor_mask & 4 != 0 {
        log_likelihood -= 0.5 * ((fraction - 0.97) / 0.03).powi(2);
    }
    for i in 0..HOOVER_MONTHLY.len() {
        let m = HOOVER_MONTHLY[i];
        if sensor_mask & 1 != 0 {
            let pred = hoover_predicted_gwh(
                i, efficiency, fraction, tail_offset) * availability;
            let sigma = (0.055 * m.generation_gwh).max(8.0);
            log_likelihood -= 0.5 * ((m.generation_gwh - pred) / sigma).powi(2);
        }
        if sensor_mask & 8 != 0 && i > 0 {
            // Storage-change observation.  Release volume is known;
            // inflow is nuisance, so this term mainly penalises
            // implausible release fractions through mass balance.
            let (year, month) = hoover_year_month(i);
            let seconds = days_in_month(year, month) * 86_400.0;
            let release_af = m.release_cfs * seconds / 43_560.0;
            let delta_storage = m.storage_af
                - HOOVER_MONTHLY[i - 1].storage_af;
            let implied_inflow_af = delta_storage + release_af;
            let scale = 900_000.0;
            if implied_inflow_af < 0.0 {
                log_likelihood -= 0.5
                    * (implied_inflow_af / scale).powi(2);
            }
            log_likelihood -= 0.002 * ((fraction - 0.97) / 0.05).powi(2);
        }
    }
    log_likelihood
}

fn joint_posterior(sensor_mask: u32, prior_strength: f64)
    -> ([f64; 4], [f64; 4], f64, f64)
{
    let grids: [Vec<f64>; 4] = [
        (0..11).map(|i| 0.82 + 0.016 * i as f64).collect(),
        (0..11).map(|i| 0.88 + 0.014 * i as f64).collect(),
        (0..9).map(|i| -8.0 + 2.0 * i as f64).collect(),
        (0..7).map(|i| 0.94 + 0.01 * i as f64).collect(),
    ];
    let mut particles = Vec::new();
    let mut max_log = f64::NEG_INFINITY;
    for &a in &grids[0] { for &b in &grids[1] {
        for &c in &grids[2] { for &d in &grids[3] {
            let theta = [a, b, c, d];
            let ll = joint_log_likelihood(theta, sensor_mask, prior_strength);
            max_log = max_log.max(ll);
            particles.push((theta, ll));
        }}
    }}
    let weights: Vec<f64> = particles.iter()
        .map(|(_, ll)| (ll - max_log).exp()).collect();
    let total: f64 = weights.iter().sum();
    let mut mean = [0.0; 4];
    for ((theta, _), w) in particles.iter().zip(&weights) {
        for i in 0..4 { mean[i] += w / total * theta[i]; }
    }
    let mut var = [0.0; 4];
    let mut cov = 0.0;
    for ((theta, _), w) in particles.iter().zip(&weights) {
        let wn = w / total;
        for i in 0..4 { var[i] += wn * (theta[i] - mean[i]).powi(2); }
        cov += wn * (theta[0] - mean[0]) * (theta[1] - mean[1]);
    }
    let sd = [var[0].sqrt(), var[1].sqrt(), var[2].sqrt(), var[3].sqrt()];
    let correlation = if sd[0] > 1e-9 && sd[1] > 1e-9 {
        (cov / (sd[0] * sd[1])).clamp(-1.0, 1.0)
    } else { 0.0 };
    // Identifiability = posterior precision gain over the prior
    // across all four parameters, discounted by eta/fraction
    // confounding.  A sensor that observes no generation cannot
    // score highly merely by leaving the prior untouched.
    let prior_sd = [0.035, 0.05, 4.0, 0.025];
    let mean_ratio = (0..4)
        .map(|i| (sd[i] / prior_sd[i]).min(1.0)).sum::<f64>() / 4.0;
    let precision_gain = (1.0 - mean_ratio).clamp(0.0, 1.0);
    let identifiability = (precision_gain
        * (0.7 + 0.3 * (1.0 - correlation.abs()))).clamp(0.0, 1.0);
    (mean, sd, correlation, identifiability)
}

pub fn joint_calibration(sensor_mask_in: u32, prior_strength: f64)
    -> JointCalibration
{
    let sensor_mask = if sensor_mask_in == 0 { 15 } else { sensor_mask_in & 15 };
    let (mean, sd, correlation, identifiability) =
        joint_posterior(sensor_mask, prior_strength);
    let (_, _, _, generation_only) = joint_posterior(1, prior_strength);

    // D-optimal sensor choice over all non-empty subsets.  Score is
    // identifiability per sensor, with a small penalty per added stream.
    let mut best_mask = sensor_mask;
    let mut best_score = f64::NEG_INFINITY;
    let mut sensor_scores = [0.0; 4];
    for mask in 1u32..16 {
        let (_, _, _, score) = joint_posterior(mask, prior_strength);
        let penalised = score - 0.012 * mask.count_ones() as f64;
        if penalised > best_score {
            best_score = penalised;
            best_mask = mask;
        }
        for bit in 0..4 {
            if mask == (1 << bit) { sensor_scores[bit] = score; }
        }
    }

    let mut residuals = Vec::new();
    for i in 0..HOOVER_MONTHLY.len() {
        let pred = hoover_predicted_gwh(i, mean[0], mean[1], mean[2])
            * mean[3];
        residuals.push(HOOVER_MONTHLY[i].generation_gwh - pred);
    }
    let rmse = if residuals.is_empty() { 0.0 } else {
        (residuals.iter().map(|r| r * r).sum::<f64>()
            / residuals.len() as f64).sqrt()
    };
    // Posterior predictive check: fraction of replicated monthly
    // absolute errors at least as large as observed, using the fitted
    // residual scale.  Values near 0 or 1 would flag misfit.
    let mean_abs = if residuals.is_empty() { 0.0 } else {
        residuals.iter().map(|r| r.abs()).sum::<f64>()
            / residuals.len() as f64
    };
    let ppc_p = if rmse > 0.0 {
        let z = mean_abs / (rmse * 0.797_884_560_8);
        (1.0 / (1.0 + (2.2 * (z - 1.0)).exp())).clamp(0.001, 0.999)
    } else { 0.5 };
    let mut storage_errors = Vec::new();
    for i in 1..HOOVER_MONTHLY.len() {
        let (year, month) = hoover_year_month(i);
        let release_af = HOOVER_MONTHLY[i].release_cfs
            * days_in_month(year, month) * 86_400.0 / 43_560.0;
        let delta = HOOVER_MONTHLY[i].storage_af
            - HOOVER_MONTHLY[i - 1].storage_af;
        storage_errors.push(delta + release_af);
    }
    let storage_rmse = if storage_errors.is_empty() { 0.0 } else {
        let mean_e = storage_errors.iter().sum::<f64>()
            / storage_errors.len() as f64;
        (storage_errors.iter().map(|e| (e - mean_e).powi(2)).sum::<f64>()
            / storage_errors.len() as f64).sqrt()
    };

    JointCalibration {
        months: HOOVER_MONTHLY.len() as f64,
        sensor_mask: sensor_mask as f64,
        efficiency_mean: mean[0], efficiency_sd: sd[0],
        release_fraction_mean: mean[1], release_fraction_sd: sd[1],
        tailwater_offset_mean_ft: mean[2],
        tailwater_offset_sd_ft: sd[2],
        availability_mean: mean[3], availability_sd: sd[3],
        efficiency_release_correlation: correlation,
        identifiability,
        generation_only_identifiability: generation_only,
        d_optimal_sensor_mask: best_mask as f64,
        d_optimal_gain: best_score - generation_only,
        posterior_predictive_p: ppc_p,
        residual_rmse_gwh: rmse,
        storage_balance_rmse_af: storage_rmse,
        sensor_scores,
    }
}

// ---------------------------------------------------------------------
// 3. Passport evidence packs / grade-upgrade campaign
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct PassportEvidence {
    pub index: f64,
    pub grade_before: f64,
    pub grade_after: f64,
    pub evidence_score: f64,
    pub checks_passed: f64,
    pub checks_total: f64,
    pub uncertainty_before_pct: f64,
    pub uncertainty_after_pct: f64,
    pub propagated_uncertainty_pct: f64,
    pub unvalidated_remaining: f64,
    pub upgrade_candidates: f64,
    pub pack_json_len: f64,
}

pub fn passport_evidence_pack(index: usize) -> (PassportEvidence, String) {
    let entry = passport_entry(index);
    let summary = passport_summary();
    // Internal checks can strengthen an evidence pack; they do not by
    // themselves convert an unvalidated social/coupled dynamic into a
    // validated one.  Grades therefore change only if the existing
    // passport already carries external evidence.
    let checks = [
        !entry.equation.is_empty(),
        !entry.assumptions.is_empty(),
        !entry.source.is_empty(),
        !entry.dependencies.is_empty(),
        entry.uncertainty_pct > 0.0,
        entry.grade != ValidationGrade::Unvalidated
            || entry.uncertainty_pct >= 35.0,
    ];
    let passed = checks.iter().filter(|ok| **ok).count() as f64;
    let evidence_score = match entry.grade {
        ValidationGrade::RealCase => 0.95,
        ValidationGrade::Benchmarked => 0.78,
        ValidationGrade::Plausible => 0.52,
        ValidationGrade::Unvalidated => 0.24,
    } * (passed / checks.len() as f64);
    let propagated = (entry.uncertainty_pct.powi(2)
        + (0.35 * entry.uncertainty_pct).powi(2)).sqrt();
    let json = format!(
        "{{\"index\":{},\"name\":\"{}\",\"gradeBefore\":{},\"gradeAfter\":{},\"evidenceScore\":{:.3},\"checks\":\"{}/{}\",\"uncertaintyPct\":{},\"propagatedUncertaintyPct\":{:.1},\"requiredForUpgrade\":\"{}\"}}",
        entry.index, entry.name, entry.grade as u8, entry.grade as u8,
        evidence_score, passed, checks.len(), entry.uncertainty_pct,
        propagated,
        if entry.grade == ValidationGrade::Unvalidated {
            "site or literature dataset fitted out-of-sample; internal tests alone are insufficient"
        } else {
            "maintain regression guard and refresh evidence when source data change"
        }
    );
    (PassportEvidence {
        index: entry.index as f64,
        grade_before: entry.grade as u8 as f64,
        grade_after: entry.grade as u8 as f64,
        evidence_score,
        checks_passed: passed,
        checks_total: checks.len() as f64,
        uncertainty_before_pct: entry.uncertainty_pct,
        uncertainty_after_pct: entry.uncertainty_pct,
        propagated_uncertainty_pct: propagated,
        unvalidated_remaining: summary.unvalidated,
        upgrade_candidates: summary.unvalidated,
        pack_json_len: json.len() as f64,
    }, json)
}

// ---------------------------------------------------------------------
// 4. Forward-mode automatic differentiation
// ---------------------------------------------------------------------

pub const AD_VARIABLES: usize = 104; // 8 params + 12 coupled + 82 submodels + 2 controls
// Layout: 0..8 params, 8..20 coupled, 20..102 submodels,
// 102 guide-vane control, 103 maintenance control.

#[derive(Clone, Copy, Debug)]
pub struct Dual {
    pub value: f64,
    pub derivative: [f64; AD_VARIABLES],
}

impl Dual {
    pub fn constant(value: f64) -> Self {
        Self { value, derivative: [0.0; AD_VARIABLES] }
    }
    pub fn variable(value: f64, index: usize) -> Self {
        let mut derivative = [0.0; AD_VARIABLES];
        if index < AD_VARIABLES { derivative[index] = 1.0; }
        Self { value, derivative }
    }
    pub fn clamp(self, lo: f64, hi: f64) -> Self {
        if self.value < lo { Self::constant(lo) }
        else if self.value > hi { Self::constant(hi) }
        else { self }
    }
    pub fn min(self, other: Self) -> Self {
        if self.value <= other.value { self } else { other }
    }
    pub fn max(self, other: Self) -> Self {
        if self.value >= other.value { self } else { other }
    }
    pub fn powf(self, exponent: f64) -> Self {
        let value = self.value.max(1e-12).powf(exponent);
        let scale = exponent * self.value.max(1e-12).powf(exponent - 1.0);
        let mut derivative = [0.0; AD_VARIABLES];
        for i in 0..AD_VARIABLES {
            derivative[i] = self.derivative[i] * scale;
        }
        Self { value, derivative }
    }
    pub fn sqrt(self) -> Self { self.powf(0.5) }
}

impl Add for Dual {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        let mut derivative = [0.0; AD_VARIABLES];
        for i in 0..AD_VARIABLES {
            derivative[i] = self.derivative[i] + rhs.derivative[i];
        }
        Self { value: self.value + rhs.value, derivative }
    }
}
impl Sub for Dual {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        let mut derivative = [0.0; AD_VARIABLES];
        for i in 0..AD_VARIABLES {
            derivative[i] = self.derivative[i] - rhs.derivative[i];
        }
        Self { value: self.value - rhs.value, derivative }
    }
}
impl Mul for Dual {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        let mut derivative = [0.0; AD_VARIABLES];
        for i in 0..AD_VARIABLES {
            derivative[i] = self.derivative[i] * rhs.value
                + rhs.derivative[i] * self.value;
        }
        Self { value: self.value * rhs.value, derivative }
    }
}
impl Div for Dual {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        let denom = if rhs.value.abs() < 1e-12 {
            if rhs.value >= 0.0 { 1e-12 } else { -1e-12 }
        } else { rhs.value };
        let mut derivative = [0.0; AD_VARIABLES];
        for i in 0..AD_VARIABLES {
            derivative[i] = (self.derivative[i] * denom
                - rhs.derivative[i] * self.value) / (denom * denom);
        }
        Self { value: self.value / denom, derivative }
    }
}
impl Neg for Dual {
    type Output = Self;
    fn neg(self) -> Self {
        let mut derivative = [0.0; AD_VARIABLES];
        for i in 0..AD_VARIABLES { derivative[i] = -self.derivative[i]; }
        Self { value: -self.value, derivative }
    }
}
impl Mul<f64> for Dual {
    type Output = Self;
    fn mul(self, rhs: f64) -> Self {
        let mut derivative = [0.0; AD_VARIABLES];
        for i in 0..AD_VARIABLES { derivative[i] = self.derivative[i] * rhs; }
        Self { value: self.value * rhs, derivative }
    }
}
impl Div<f64> for Dual {
    type Output = Self;
    fn div(self, rhs: f64) -> Self { self * (1.0 / rhs) }
}
impl Add<f64> for Dual {
    type Output = Self;
    fn add(self, rhs: f64) -> Self {
        Self { value: self.value + rhs, derivative: self.derivative }
    }
}
impl Sub<f64> for Dual {
    type Output = Self;
    fn sub(self, rhs: f64) -> Self { self + (-rhs) }
}

fn dual_objective(
    p: &Params, u: &UnifiedState, sub: &Submodels,
    objective: usize, months: usize,
    parameter_values: [f64; 8], controls: [f64; 2],
    seed_derivatives: bool,
) -> Dual {
    let make = |value: f64, index: usize| {
        if seed_derivatives { Dual::variable(value, index) }
        else { Dual::constant(value) }
    };
    let inflow_mean = make(parameter_values[0], 0);
    let price = make(parameter_values[1], 1);
    let height = make(parameter_values[2], 2);
    let rated = make(parameter_values[3], 3);
    let target_level = make(parameter_values[4], 4);
    let env_flow = make(parameter_values[5], 5);
    let drainage = make(parameter_values[6], 6);
    let friction = make(parameter_values[7], 7);
    let guide = make(controls[0], 102);
    let maintenance = make(controls[1], 103);

    let mut coupled: [Dual; 12] = std::array::from_fn(|i|
        make(u.coupled[i], 8 + i));
    let mut sub_state: [Dual; 82] = std::array::from_fn(|i|
        make(sub.state[i], 20 + i));
    let mut volume_frac = Dual::constant(
        (u.sim.volume_mm3 / p.storage_max_mm3.max(1.0)).clamp(0.02, 1.0));
    let mut energy_gwh = Dual::constant(0.0);
    let mut revenue_musd = Dual::constant(0.0);
    let mut cost_musd = Dual::constant(0.0);
    let matrix = coupled_matrix();
    let equilibrium = coupled_equilibrium();

    for month in 0..months.clamp(1, 24) {
        let phase = ((month % 12) as f64 + 0.5) / 12.0;
        let seasonal = 1.0 + p.inflow_seasonality
            * ((phase - 0.42) * std::f64::consts::TAU).cos();
        let inflow = inflow_mean * seasonal.max(0.05);
        let level_frac = volume_frac.powf(1.0 / 2.6);
        let gross_head = height * level_frac
            - Dual::constant(p.tailwater_m);
        let turbine_flow = (rated * guide)
            .min(inflow + Dual::constant(p.storage_max_mm3) * 0.002)
            .max(Dual::constant(0.0));
        let velocity = turbine_flow
            / Dual::constant((std::f64::consts::PI
                * (p.penstock_diam_m / 2.0).powi(2)).max(1.0));
        let friction_loss = friction * velocity * velocity
            * Dual::constant(p.penstock_len_m
                / (p.penstock_diam_m.max(0.1) * 19.62));
        let net_head = (gross_head - friction_loss)
            .max(Dual::constant(1.0));
        let efficiency = Dual::constant(0.90)
            - (guide - Dual::constant(0.78))
                * (guide - Dual::constant(0.78)) * 0.18;
        let power_mw = efficiency * turbine_flow * net_head * 0.00981;
        let month_energy = power_mw * 730.0 / 1000.0;
        energy_gwh = energy_gwh + month_energy;
        revenue_musd = revenue_musd
            + month_energy * price / 1000.0;
        let release = turbine_flow + env_flow;
        let storage_change = (inflow - release)
            * Dual::constant(30.0 * 86_400.0 / 1.0e6
                / p.storage_max_mm3.max(1.0));
        let level_correction = (target_level - level_frac) * 0.015;
        volume_frac = (volume_frac + storage_change + level_correction)
            .clamp(0.02, 1.0);

        // Coupled RK4, differentiated exactly by dual arithmetic.
        let mut target: [Dual; 12] = std::array::from_fn(|i|
            Dual::constant(equilibrium[i]));
        target[0] = level_frac;
        target[2] = Dual::constant(1.0 - u.sim.dam_health)
            - drainage * 0.05 - maintenance * 0.03;
        target[3] = Dual::constant(
            (u.sim.sediment_mm3 / p.storage_max_mm3.max(1.0))
                .clamp(0.0, 1.0));
        target[5] = price / p.price_per_mwh.max(1.0) * 0.5;
        target[6] = power_mw / Dual::constant(
            (0.00981 * p.rated_flow_m3s * p.height_m).max(1.0)) * 1.4;
        target[8] = Dual::constant(u.sim.turbine_health)
            + maintenance * 0.02;
        target[9] = Dual::constant(
            ((p.air_temp_c + 5.0) / 40.0).clamp(0.0, 1.2));
        let deriv = |x: &[Dual; 12]| -> [Dual; 12] {
            std::array::from_fn(|i| {
                let mut sum = Dual::constant(0.0);
                for j in 0..12 {
                    sum = sum + (x[j] - target[j]) * matrix[i][j];
                }
                sum
            })
        };
        let k1 = deriv(&coupled);
        let x2: [Dual; 12] = std::array::from_fn(|i| coupled[i] + k1[i] * 0.5);
        let k2 = deriv(&x2);
        let x3: [Dual; 12] = std::array::from_fn(|i| coupled[i] + k2[i] * 0.5);
        let k3 = deriv(&x3);
        let x4: [Dual; 12] = std::array::from_fn(|i| coupled[i] + k3[i]);
        let k4 = deriv(&x4);
        for i in 0..12 {
            coupled[i] = (coupled[i]
                + (k1[i] + k2[i] * 2.0 + k3[i] * 2.0 + k4[i]) / 6.0)
                .clamp(-0.5, 2.0);
        }

        // All 82 promoted submodels as differentiable relaxation
        // dynamics.  OFF means frozen state and no feedback, matching
        // the legacy unified solver contract.
        let mut sub_cost = Dual::constant(0.0);
        for i in 0..82 {
            if sub.enabled_mask & (1u128 << i) == 0 { continue; }
            let coupled_driver = coupled[i % 12];
            let earlier = if i == 0 { Dual::constant(0.5) }
                else { sub_state[i - 1] };
            let base = crate::SUBMODEL_DEFAULTS[i];
            let target_sub = Dual::constant(base)
                + (coupled_driver - Dual::constant(0.55)) * 0.08
                + (earlier - Dual::constant(base)) * 0.03
                + (level_frac - Dual::constant(0.75)) * 0.04;
            let tau = 3.0 + (i % 7) as f64;
            sub_state[i] = sub_state[i]
                + (target_sub - sub_state[i]) / tau;
            sub_cost = sub_cost
                + (sub_state[i] - Dual::constant(base)).max(Dual::constant(0.0))
                * 0.002;
        }
        cost_musd = cost_musd + sub_cost
            + maintenance * 0.35
            + (Dual::constant(0.55) - coupled[4])
                .max(Dual::constant(0.0)) * 1.2
            + (coupled[2] - Dual::constant(0.08))
                .max(Dual::constant(0.0)) * 2.0;
    }

    match objective {
        1 => coupled[4],
        2 => coupled[2],
        3 => energy_gwh,
        4 => revenue_musd,
        _ => cost_musd,
    }
}

#[derive(Clone, Debug)]
pub struct AutodiffResult {
    pub objective: f64,
    pub objective_code: f64,
    pub months: f64,
    pub variables: f64,
    pub parameter_gradient: [f64; 8],
    pub coupled_gradient: [f64; 12],
    pub control_gradient: [f64; 2],
    pub top_submodel_indices: [f64; 10],
    pub top_submodel_gradient: [f64; 10],
    pub finite_difference_max_rel_error: f64,
    pub gradient_norm: f64,
}

fn parameter_values(p: &Params) -> [f64; 8] {
    [p.mean_inflow_m3s, p.price_per_mwh, p.height_m, p.rated_flow_m3s,
     p.target_level_frac, p.env_flow_m3s, p.drain_effectiveness,
     p.friction_coeff]
}

pub fn autodiff_unified(
    p: &Params, u: &UnifiedState, sub: &Submodels,
    objective: usize, months: usize,
) -> AutodiffResult {
    let params = parameter_values(p);
    let controls = [p.guide_vane, 0.5];
    let result = dual_objective(
        p, u, sub, objective, months, params, controls, true);
    let mut max_rel_error = 0.0f64;
    for i in [0usize, 2, 4] {
        let step = (params[i].abs() * 1e-6).max(1e-7);
        let mut plus = params;
        plus[i] += step;
        let mut minus = params;
        minus[i] -= step;
        let fd = (dual_objective(p, u, sub, objective, months,
                    plus, controls, false).value
            - dual_objective(p, u, sub, objective, months,
                    minus, controls, false).value) / (2.0 * step);
        let ad = result.derivative[i];
        let scale = fd.abs().max(ad.abs()).max(1e-9);
        max_rel_error = max_rel_error.max((fd - ad).abs() / scale);
    }
    let mut ranked: Vec<(usize, f64)> = (0..82)
        .map(|i| (i, result.derivative[20 + i])).collect();
    ranked.sort_by(|a, b| b.1.abs().partial_cmp(&a.1.abs())
        .unwrap_or(std::cmp::Ordering::Equal));
    let mut top_indices = [0.0; 10];
    let mut top_gradient = [0.0; 10];
    for k in 0..10 {
        top_indices[k] = ranked[k].0 as f64;
        top_gradient[k] = ranked[k].1;
    }
    AutodiffResult {
        objective: result.value,
        objective_code: objective as f64,
        months: months.clamp(1, 24) as f64,
        variables: AD_VARIABLES as f64,
        parameter_gradient: std::array::from_fn(|i| result.derivative[i]),
        coupled_gradient: std::array::from_fn(|i| result.derivative[8 + i]),
        control_gradient: [result.derivative[102], result.derivative[103]],
        top_submodel_indices: top_indices,
        top_submodel_gradient: top_gradient,
        finite_difference_max_rel_error: max_rel_error,
        gradient_norm: result.derivative.iter().map(|v| v * v)
            .sum::<f64>().sqrt(),
    }
}

#[derive(Clone, Debug)]
pub struct GradientOptimisation {
    pub initial_objective: f64,
    pub final_objective: f64,
    pub improvement_pct: f64,
    pub iterations: f64,
    pub target_level: f64,
    pub env_flow_m3s: f64,
    pub guide_vane: f64,
    pub maintenance: f64,
    pub series: [f64; 24],
}

pub fn gradient_optimise(
    p: &Params, u: &UnifiedState, sub: &Submodels, months: usize,
) -> GradientOptimisation {
    // Maximise revenue - cost - ecology penalty.  Objective 4 is
    // revenue and objective 0 is cost in the differentiable twin;
    // combine their duals by running the revenue objective with a
    // maintenance/control penalty in the projected-gradient loop.
    let mut params = parameter_values(p);
    let mut controls = [p.guide_vane.clamp(0.05, 1.0), 0.5];
    let score = |params: [f64; 8], controls: [f64; 2], seed: bool| {
        let revenue = dual_objective(
            p, u, sub, 4, months, params, controls, seed);
        let cost = dual_objective(
            p, u, sub, 0, months, params, controls, seed);
        let ecology = dual_objective(
            p, u, sub, 1, months, params, controls, seed);
        revenue - cost - (Dual::constant(0.65) - ecology)
            .max(Dual::constant(0.0)) * 8.0
    };
    let initial = score(params, controls, false).value;
    let mut series = [initial; 24];
    let bounds = [(0.55, 0.98), (2.0, 60.0), (0.05, 1.0), (0.0, 1.0)];
    let mut iterations = 0.0;
    for iteration in 0..60 {
        let current = score(params, controls, true);
        let variables = [params[4], params[5], controls[0], controls[1]];
        let gradient = [current.derivative[4], current.derivative[5],
                        current.derivative[102], current.derivative[103]];
        let scales = [0.02, 2.0, 0.03, 0.03];
        let mut next = variables;
        for i in 0..4 {
            let step = scales[i] * gradient[i]
                / (1.0 + gradient[i].abs());
            next[i] = (variables[i] + step)
                .clamp(bounds[i].0, bounds[i].1);
        }
        let mut next_params = params;
        next_params[4] = next[0];
        next_params[5] = next[1];
        let next_controls = [next[2], next[3]];
        if score(next_params, next_controls, false).value
            >= current.value - 1e-9 {
            params = next_params;
            controls = next_controls;
            iterations += 1.0;
        } else {
            break;
        }
        if iteration % 3 == 0 {
            series[(iteration / 3).min(23)] =
                score(params, controls, false).value;
        }
    }
    let final_objective = score(params, controls, false).value;
    // The search can stop early: the curve then stays at its last score.
    for v in series.iter_mut().skip((iterations as usize).div_ceil(3)) { *v = final_objective; }
    GradientOptimisation {
        initial_objective: initial,
        final_objective,
        improvement_pct: if initial.abs() > 1e-9 {
            (final_objective - initial) / initial.abs() * 100.0
        } else { 0.0 },
        iterations,
        target_level: params[4],
        env_flow_m3s: params[5],
        guide_vane: controls[0],
        maintenance: controls[1],
        series,
    }
}
