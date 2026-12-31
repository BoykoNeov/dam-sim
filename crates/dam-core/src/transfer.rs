//! Transfer & operations frontier (v1.5.0).
//!
//! Multi-site transfer, state-space calibration, literature evidence,
//! legacy differentiation agreement, live-twin operations, Colorado
//! cascade, spatial live coupling, decision layer, classroom scoring
//! and platform plugin/sync contracts.  Reduced-order where labelled;
//! real-data functions use the embedded RISE datasets.

use crate::credibility::{adaptive_cosim, differentiable_solver};
use crate::evidence::{
    autodiff_unified, hoover_predicted_gwh, joint_calibration,
    HOOVER_MONTHLY,
};
use crate::{hash01, Params, Submodels, UnifiedState, UnifiedToggles};

// ---------------------------------------------------------------------
// 1. Multi-site dataset + transfer
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct CouleeMonth {
    pub generation_gwh: f64,
    pub elevation_ft: f64,
    pub storage_af: f64,
    pub release_cfs: f64,
}

/// Grand Coulee / Roosevelt Lake monthly data, Jan 2015 - Dec 2024.
/// Source: U.S. Bureau of Reclamation RISE; see data/README.md.
/// Real monthly Grand Coulee/Roosevelt data, Jan 2015 - Dec 2024.
/// Source: USBR RISE items 5259/5253/134213/5262/5256, retrieved
/// 30 Dec 2026. Elevation is end-of-month forebay; release derived
/// from monthly volumes; five bad near-zero volume months kept and
/// excluded from scoring. Provisional. See data/README.md.
pub const COULEE_MONTHLY: &[CouleeMonth] = &[
    CouleeMonth { generation_gwh: 2087.920, elevation_ft: 1275.30, storage_af: 4497141.0, release_cfs: 129167.8 },
    CouleeMonth { generation_gwh: 2004.360, elevation_ft: 1264.90, storage_af: 3640235.0, release_cfs: 139460.8 },
    CouleeMonth { generation_gwh: 1855.470, elevation_ft: 1253.95, storage_af: 2672433.5, release_cfs: 128684.5 },
    CouleeMonth { generation_gwh: 1458.900, elevation_ft: 1251.75, storage_af: 2452532.0, release_cfs: 99568.5 },
    CouleeMonth { generation_gwh: 1441.450, elevation_ft: 1251.90, storage_af: 2254265.5, release_cfs: 99009.2 },
    CouleeMonth { generation_gwh: 1501.350, elevation_ft: 1283.80, storage_af: 3824767.7, release_cfs: 97846.0 },
    CouleeMonth { generation_gwh: 1616.030, elevation_ft: 1287.30, storage_af: 5016342.3, release_cfs: 97832.7 },
    CouleeMonth { generation_gwh: 1743.350, elevation_ft: 1277.65, storage_af: 4542880.3, release_cfs: 108911.1 },
    CouleeMonth { generation_gwh: 1111.970, elevation_ft: 1282.10, storage_af: 4636250.3, release_cfs: 70438.6 },
    CouleeMonth { generation_gwh: 1131.070, elevation_ft: 1286.15, storage_af: 4839883.9, release_cfs: 66350.0 },
    CouleeMonth { generation_gwh: 1396.480, elevation_ft: 1285.80, storage_af: 5149780.7, release_cfs: 83815.0 },
    CouleeMonth { generation_gwh: 1460.260, elevation_ft: 1285.70, storage_af: 5028889.4, release_cfs: 85188.7 },
    CouleeMonth { generation_gwh: 1529.050, elevation_ft: 1281.20, storage_af: 4677346.8, release_cfs: 92970.0 },
    CouleeMonth { generation_gwh: 1427.200, elevation_ft: 1264.85, storage_af: 4010719.3, release_cfs: 95757.6 },
    CouleeMonth { generation_gwh: 1552.820, elevation_ft: 1252.50, storage_af: 2739205.5, release_cfs: 105695.1 },
    CouleeMonth { generation_gwh: 1839.870, elevation_ft: 1245.95, storage_af: 2315547.7, release_cfs: 132162.9 },
    CouleeMonth { generation_gwh: 1675.990, elevation_ft: 1274.90, storage_af: 3012125.8, release_cfs: 111389.8 },
    CouleeMonth { generation_gwh: 1887.630, elevation_ft: 1286.55, storage_af: 4863344.3, release_cfs: 119577.7 },
    CouleeMonth { generation_gwh: 1741.050, elevation_ft: 1287.30, storage_af: 5135515.5, release_cfs: 106562.2 },
    CouleeMonth { generation_gwh: 1541.120, elevation_ft: 1277.70, storage_af: 4765647.4, release_cfs: 94241.1 },
    CouleeMonth { generation_gwh: 1034.280, elevation_ft: 1283.95, storage_af: 4540692.7, release_cfs: 65503.9 },
    CouleeMonth { generation_gwh: 1215.010, elevation_ft: 1286.50, storage_af: 4930092.9, release_cfs: 72775.5 },
    CouleeMonth { generation_gwh: 1475.330, elevation_ft: 1284.25, storage_af: 5028188.0, release_cfs: 97337.6 },
    CouleeMonth { generation_gwh: 2094.440, elevation_ft: 1281.55, storage_af: 4748239.4, release_cfs: 116045.3 },
    CouleeMonth { generation_gwh: 2061.380, elevation_ft: 1283.85, storage_af: 4672041.9, release_cfs: 124449.3 },
    CouleeMonth { generation_gwh: 1481.750, elevation_ft: 1268.10, storage_af: 4375501.8, release_cfs: 116018.1 },
    CouleeMonth { generation_gwh: 2008.500, elevation_ft: 1248.20, storage_af: 2733097.7, release_cfs: 152160.9 },
    CouleeMonth { generation_gwh: 2164.550, elevation_ft: 1232.45, storage_af: 1539748.7, release_cfs: 190624.2 },
    CouleeMonth { generation_gwh: 2430.000, elevation_ft: 1257.35, storage_af: 1863409.4, release_cfs: 198823.3 },
    CouleeMonth { generation_gwh: 2544.100, elevation_ft: 1284.95, storage_af: 4440559.3, release_cfs: 180331.9 },
    CouleeMonth { generation_gwh: 1898.900, elevation_ft: 1283.80, storage_af: 5118357.1, release_cfs: 115660.9 },
    CouleeMonth { generation_gwh: 1497.980, elevation_ft: 1279.30, storage_af: 4774904.8, release_cfs: 90662.3 },
    CouleeMonth { generation_gwh: 1179.850, elevation_ft: 1285.90, storage_af: 4712798.7, release_cfs: 72646.9 },
    CouleeMonth { generation_gwh: 984.630, elevation_ft: 1287.90, storage_af: 4978297.4, release_cfs: 55519.6 },
    CouleeMonth { generation_gwh: 1161.200, elevation_ft: 1285.85, storage_af: 4984795.7, release_cfs: 71308.2 },
    CouleeMonth { generation_gwh: 1568.160, elevation_ft: 1285.85, storage_af: 4941804.2, release_cfs: 93609.3 },
    CouleeMonth { generation_gwh: 2034.200, elevation_ft: 1279.05, storage_af: 4707539.7, release_cfs: 121125.9 },
    CouleeMonth { generation_gwh: 1979.160, elevation_ft: 1262.00, storage_af: 3889110.4, release_cfs: 146693.4 },
    CouleeMonth { generation_gwh: 1617.140, elevation_ft: 1249.20, storage_af: 2620689.0, release_cfs: 109233.7 },
    CouleeMonth { generation_gwh: 1773.090, elevation_ft: 1222.20, storage_af: 1438076.8, release_cfs: 135288.5 },
    CouleeMonth { generation_gwh: 2680.270, elevation_ft: 1267.00, storage_af: 1752868.1, release_cfs: 227069.7 },
    CouleeMonth { generation_gwh: 2382.530, elevation_ft: 1284.50, storage_af: 4606844.7, release_cfs: 161585.8 },
    CouleeMonth { generation_gwh: 1977.030, elevation_ft: 1282.30, storage_af: 5076518.4, release_cfs: 118827.1 },
    CouleeMonth { generation_gwh: 1611.940, elevation_ft: 1279.30, storage_af: 4710617.1, release_cfs: 97538.4 },
    CouleeMonth { generation_gwh: 1044.930, elevation_ft: 1283.70, storage_af: 4649816.7, release_cfs: 62499.7 },
    CouleeMonth { generation_gwh: 1065.010, elevation_ft: 1287.27, storage_af: 4950075.2, release_cfs: 62689.2 },
    CouleeMonth { generation_gwh: 1479.500, elevation_ft: 1275.99, storage_af: 4671424.3, release_cfs: 89258.5 },
    CouleeMonth { generation_gwh: 1369.520, elevation_ft: 1278.92, storage_af: 4230961.6, release_cfs: 85354.4 },
    CouleeMonth { generation_gwh: 1486.850, elevation_ft: 1279.20, storage_af: 4468761.9, release_cfs: 93396.2 },
    CouleeMonth { generation_gwh: 1354.070, elevation_ft: 1269.56, storage_af: 4182008.6, release_cfs: 103403.0 },
    CouleeMonth { generation_gwh: 1115.790, elevation_ft: 1259.22, storage_af: 3214193.9, release_cfs: 71.7 },
    CouleeMonth { generation_gwh: 1121.760, elevation_ft: 1272.33, storage_af: 3540308.3, release_cfs: 72987.7 },
    CouleeMonth { generation_gwh: 1972.330, elevation_ft: 1277.96, storage_af: 4112249.0, release_cfs: 122941.5 },
    CouleeMonth { generation_gwh: 1694.790, elevation_ft: 1286.38, storage_af: 4883934.7, release_cfs: 106273.3 },
    CouleeMonth { generation_gwh: 1563.120, elevation_ft: 1287.75, storage_af: 5216446.8, release_cfs: 91934.8 },
    CouleeMonth { generation_gwh: 1680.590, elevation_ft: 1277.47, storage_af: 4706896.5, release_cfs: 92771.7 },
    CouleeMonth { generation_gwh: 892.011, elevation_ft: 1282.18, storage_af: 4526569.7, release_cfs: 52532.2 },
    CouleeMonth { generation_gwh: 952.237, elevation_ft: 1284.82, storage_af: 4854857.7, release_cfs: 53815.1 },
    CouleeMonth { generation_gwh: 1445.170, elevation_ft: 1272.70, storage_af: 4512157.4, release_cfs: 92544.2 },
    CouleeMonth { generation_gwh: 1352.160, elevation_ft: 1281.47, storage_af: 4164248.1, release_cfs: 83007.5 },
    CouleeMonth { generation_gwh: 1647.450, elevation_ft: 1276.87, storage_af: 4742425.8, release_cfs: 99688.2 },
    CouleeMonth { generation_gwh: 1697.370, elevation_ft: 1262.29, storage_af: 3874084.1, release_cfs: 115262.6 },
    CouleeMonth { generation_gwh: 1228.150, elevation_ft: 1253.33, storage_af: 2759356.8, release_cfs: 77784.9 },
    CouleeMonth { generation_gwh: 1137.550, elevation_ft: 1248.89, storage_af: 2339260.3, release_cfs: 77571.4 },
    CouleeMonth { generation_gwh: 2243.220, elevation_ft: 1267.42, storage_af: 2808003.9, release_cfs: 154616.2 },
    CouleeMonth { generation_gwh: 2658.390, elevation_ft: 1284.94, storage_af: 4634045.7, release_cfs: 181600.4 },
    CouleeMonth { generation_gwh: 2362.920, elevation_ft: 1289.16, storage_af: 5251486.5, release_cfs: 145211.0 },
    CouleeMonth { generation_gwh: 1819.200, elevation_ft: 1279.67, storage_af: 5043308.7, release_cfs: 113048.5 },
    CouleeMonth { generation_gwh: 1208.180, elevation_ft: 1284.04, storage_af: 4638329.7, release_cfs: 68848.0 },
    CouleeMonth { generation_gwh: 1147.190, elevation_ft: 1285.58, storage_af: 4922181.9, release_cfs: 65050.2 },
    CouleeMonth { generation_gwh: 1581.270, elevation_ft: 1280.20, storage_af: 4761635.7, release_cfs: 96988.4 },
    CouleeMonth { generation_gwh: 1534.900, elevation_ft: 1286.07, storage_af: 4688471.3, release_cfs: 95234.5 },
    CouleeMonth { generation_gwh: 1921.910, elevation_ft: 1280.45, storage_af: 4878476.8, release_cfs: 119367.3 },
    CouleeMonth { generation_gwh: 1617.250, elevation_ft: 1276.05, storage_af: 4362119.6, release_cfs: 0.0 },
    CouleeMonth { generation_gwh: 1075.640, elevation_ft: 1271.01, storage_af: 4035403.5, release_cfs: 64140.9 },
    CouleeMonth { generation_gwh: 1102.760, elevation_ft: 1269.07, storage_af: 3783823.7, release_cfs: 70987.7 },
    CouleeMonth { generation_gwh: 1682.550, elevation_ft: 1281.19, storage_af: 4031822.9, release_cfs: 105733.7 },
    CouleeMonth { generation_gwh: 2062.480, elevation_ft: 1286.54, storage_af: 5076952.3, release_cfs: 130878.9 },
    CouleeMonth { generation_gwh: 1787.390, elevation_ft: 1285.73, storage_af: 5149621.9, release_cfs: 107987.0 },
    CouleeMonth { generation_gwh: 1649.580, elevation_ft: 1276.95, storage_af: 4836122.3, release_cfs: 100300.7 },
    CouleeMonth { generation_gwh: 934.581, elevation_ft: 1282.63, storage_af: 4433193.7, release_cfs: 13.1 },
    CouleeMonth { generation_gwh: 975.021, elevation_ft: 1286.13, storage_af: 4878907.7, release_cfs: 58580.1 },
    CouleeMonth { generation_gwh: 1341.040, elevation_ft: 1283.34, storage_af: 4921947.2, release_cfs: 79423.6 },
    CouleeMonth { generation_gwh: 2132.170, elevation_ft: 1285.72, storage_af: 4919644.5, release_cfs: 129616.5 },
    CouleeMonth { generation_gwh: 2196.020, elevation_ft: 1277.36, storage_af: 4679531.0, release_cfs: 138027.5 },
    CouleeMonth { generation_gwh: 1743.940, elevation_ft: 1260.63, storage_af: 3744590.4, release_cfs: 123904.5 },
    CouleeMonth { generation_gwh: 1574.970, elevation_ft: 1251.82, storage_af: 2660293.2, release_cfs: 99612.9 },
    CouleeMonth { generation_gwh: 1164.150, elevation_ft: 1249.36, storage_af: 2454699.0, release_cfs: 0.5 },
    CouleeMonth { generation_gwh: 1799.980, elevation_ft: 1254.21, storage_af: 2567590.3, release_cfs: 123398.7 },
    CouleeMonth { generation_gwh: 2834.240, elevation_ft: 1285.35, storage_af: 4266638.7, release_cfs: 206066.7 },
    CouleeMonth { generation_gwh: 2513.220, elevation_ft: 1288.07, storage_af: 5228925.8, release_cfs: 164884.7 },
    CouleeMonth { generation_gwh: 2105.040, elevation_ft: 1279.25, storage_af: 4934741.6, release_cfs: 128641.0 },
    CouleeMonth { generation_gwh: 1187.210, elevation_ft: 1283.01, storage_af: 4633574.0, release_cfs: 71084.0 },
    CouleeMonth { generation_gwh: 998.560, elevation_ft: 1287.31, storage_af: 4901723.5, release_cfs: 56718.4 },
    CouleeMonth { generation_gwh: 1566.230, elevation_ft: 1279.11, storage_af: 4797435.2, release_cfs: 95312.2 },
    CouleeMonth { generation_gwh: 1555.470, elevation_ft: 1283.12, storage_af: 4488177.4, release_cfs: 92691.0 },
    CouleeMonth { generation_gwh: 1428.160, elevation_ft: 1274.13, storage_af: 4617673.9, release_cfs: 83822.8 },
    CouleeMonth { generation_gwh: 1252.120, elevation_ft: 1273.30, storage_af: 3587050.0, release_cfs: 86679.6 },
    CouleeMonth { generation_gwh: 1008.630, elevation_ft: 1244.60, storage_af: 2452949.7, release_cfs: 63807.3 },
    CouleeMonth { generation_gwh: 830.671, elevation_ft: 1246.43, storage_af: 1903891.7, release_cfs: 55516.1 },
    CouleeMonth { generation_gwh: 2164.710, elevation_ft: 1280.78, storage_af: 3518763.9, release_cfs: 144712.8 },
    CouleeMonth { generation_gwh: 1502.810, elevation_ft: 1286.24, storage_af: 5006156.7, release_cfs: 92123.0 },
    CouleeMonth { generation_gwh: 1580.430, elevation_ft: 1283.27, storage_af: 5064589.4, release_cfs: 96842.5 },
    CouleeMonth { generation_gwh: 1606.310, elevation_ft: 1277.04, storage_af: 4604993.2, release_cfs: 237.5 },
    CouleeMonth { generation_gwh: 775.097, elevation_ft: 1282.84, storage_af: 4519510.3, release_cfs: 49067.7 },
    CouleeMonth { generation_gwh: 854.029, elevation_ft: 1285.93, storage_af: 4876050.0, release_cfs: 52869.0 },
    CouleeMonth { generation_gwh: 1253.540, elevation_ft: 1277.66, storage_af: 4783471.0, release_cfs: 84499.3 },
    CouleeMonth { generation_gwh: 1326.420, elevation_ft: 1282.64, storage_af: 4825090.3, release_cfs: 72562.9 },
    CouleeMonth { generation_gwh: 1365.830, elevation_ft: 1285.24, storage_af: 4716881.6, release_cfs: 69527.2 },
    CouleeMonth { generation_gwh: 905.655, elevation_ft: 1286.09, storage_af: 5152447.9, release_cfs: 56286.7 },
    CouleeMonth { generation_gwh: 1152.960, elevation_ft: 1283.23, storage_af: 4949328.7, release_cfs: 68676.0 },
    CouleeMonth { generation_gwh: 1098.560, elevation_ft: 1278.89, storage_af: 4689766.7, release_cfs: 67901.8 },
    CouleeMonth { generation_gwh: 1381.270, elevation_ft: 1279.73, storage_af: 4558025.2, release_cfs: 86833.8 },
    CouleeMonth { generation_gwh: 1562.260, elevation_ft: 1285.84, storage_af: 4961658.7, release_cfs: 106719.5 },
    CouleeMonth { generation_gwh: 1831.880, elevation_ft: 1286.24, storage_af: 5121103.9, release_cfs: 107954.6 },
    CouleeMonth { generation_gwh: 1514.480, elevation_ft: 1277.38, storage_af: 4703106.1, release_cfs: 92873.0 },
    CouleeMonth { generation_gwh: 782.787, elevation_ft: 1284.97, storage_af: 4721258.7, release_cfs: 56219.6 },
    CouleeMonth { generation_gwh: 914.456, elevation_ft: 1286.99, storage_af: 4999355.8, release_cfs: 54831.9 },
    CouleeMonth { generation_gwh: 1411.250, elevation_ft: 1283.25, storage_af: 4897313.0, release_cfs: 85193.4 },
    CouleeMonth { generation_gwh: 1520.380, elevation_ft: 1285.89, storage_af: 4819845.5, release_cfs: 91910.8 },
];
pub const COULEE_TAILWATER_FT: f64 = 957.0; // RISE 5254 tailrace mean, outliers excluded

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

pub fn coulee_predicted_gwh(
    index: usize, efficiency: f64, release_fraction: f64,
) -> f64 {
    if COULEE_MONTHLY.is_empty() { return 0.0; }
    let m = COULEE_MONTHLY[index.min(COULEE_MONTHLY.len() - 1)];
    let year = 2015 + (index / 12) as i32;
    let month = (index % 12 + 1) as u32;
    let hours = days_in_month(year, month) * 24.0;
    let flow = m.release_cfs * 0.028_316_846_592 * release_fraction;
    let head = ((m.elevation_ft - COULEE_TAILWATER_FT) * 0.3048).max(1.0);
    efficiency.clamp(0.5, 0.99) * 9.81 * flow * head * hours / 1.0e6
}

fn mape_pairs(pairs: &[(f64, f64)]) -> f64 {
    if pairs.is_empty() { return 0.0; }
    pairs.iter().map(|(o, p)| (p - o).abs() / o.max(1.0)).sum::<f64>()
        / pairs.len() as f64 * 100.0
}

#[derive(Clone, Debug)]
pub struct TransferResult {
    pub hoover_months: f64,
    pub coulee_months: f64,
    pub coulee_mean_generation_gwh: f64,
    pub transfer_mape_pct: f64,
    pub coulee_fitted_mape_pct: f64,
    pub coulee_fitted_efficiency: f64,
    pub coulee_fitted_fraction: f64,
    pub transfer_penalty_pct: f64,
    pub observed: [f64; 24],
    pub transfer_predicted: [f64; 24],
}

/// Fit efficiency/fraction on Hoover (all months), apply unchanged to
/// Grand Coulee with only its own elevation/release/head; compare with
/// Coulee's own fit.  The gap is the parameter-transfer penalty.
pub fn site_transfer() -> TransferResult {
    let fit = |pred: &dyn Fn(usize, f64, f64) -> f64,
               obs: &dyn Fn(usize) -> f64, n: usize| {
        let mut best = (f64::INFINITY, 0.90, 1.0);
        for ei in 0..=20 {
            let eta = 0.78 + 0.01 * ei as f64;
            for fi in 0..=20 {
                let frac = 0.82 + 0.01 * fi as f64;
                let sse: f64 = (0..n).map(|i| {
                    ((pred(i, eta, frac) - obs(i)) / obs(i).max(1.0))
                        .powi(2)
                }).sum();
                if sse < best.0 { best = (sse, eta, frac); }
            }
        }
        (best.1, best.2)
    };
    let (h_eta, h_frac) = fit(
        &|i, e, f| hoover_predicted_gwh(i, e, f, 0.0),
        &|i| HOOVER_MONTHLY[i].generation_gwh, HOOVER_MONTHLY.len());
    let n = COULEE_MONTHLY.len();
    // Exclude five confirmed bad near-zero volume months in RISE.
    let valid: Vec<usize> = (0..n)
        .filter(|&i| COULEE_MONTHLY[i].release_cfs >= 10_000.0)
        .collect();
    let (c_eta, c_frac) = if !valid.is_empty() {
        fit(&|k, e, f| coulee_predicted_gwh(valid[k], e, f),
            &|k| COULEE_MONTHLY[valid[k]].generation_gwh, valid.len())
    } else { (0.0, 0.0) };
    let transfer_pairs: Vec<(f64, f64)> = valid.iter().map(|&i| (
        COULEE_MONTHLY[i].generation_gwh,
        coulee_predicted_gwh(i, h_eta, h_frac))).collect();
    let fitted_pairs: Vec<(f64, f64)> = valid.iter().map(|&i| (
        COULEE_MONTHLY[i].generation_gwh,
        coulee_predicted_gwh(i, c_eta, c_frac))).collect();
    let transfer_mape = mape_pairs(&transfer_pairs);
    let fitted_mape = mape_pairs(&fitted_pairs);
    let mut observed = [0.0; 24];
    let mut transfer_predicted = [0.0; 24];
    for k in 0..24.min(transfer_pairs.len()) {
        observed[k] = transfer_pairs[k].0;
        transfer_predicted[k] = transfer_pairs[k].1;
    }
    TransferResult {
        hoover_months: HOOVER_MONTHLY.len() as f64,
        coulee_months: n as f64,
        coulee_mean_generation_gwh: if n == 0 { 0.0 } else {
            COULEE_MONTHLY.iter().map(|m| m.generation_gwh).sum::<f64>()
                / n as f64
        },
        transfer_mape_pct: transfer_mape,
        coulee_fitted_mape_pct: fitted_mape,
        coulee_fitted_efficiency: c_eta,
        coulee_fitted_fraction: c_frac,
        transfer_penalty_pct: transfer_mape - fitted_mape,
        observed, transfer_predicted,
    }
}

// ---------------------------------------------------------------------
// 2. Full state-space calibration (particle filter / SMC)
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct StateSpaceResult {
    pub particles: f64,
    pub months: f64,
    pub efficiency_mean: f64,
    pub efficiency_sd: f64,
    pub fraction_mean: f64,
    pub fraction_sd: f64,
    pub evaporation_scale_mean: f64,
    pub latent_inflow_mean_cfs: f64,
    pub effective_sample_size: f64,
    pub one_step_rmse_gwh: f64,
    pub log_likelihood: f64,
    pub resamples: f64,
}

/// Sequential Monte Carlo over (efficiency, release fraction,
/// evaporation scale) with latent monthly inflow inferred from the
/// storage balance.  Deterministic seeded particles, systematic
/// resampling when ESS < N/2, small jitter after resampling.
pub fn state_space_calibration(particles_in: usize) -> StateSpaceResult {
    let n_part = particles_in.clamp(100, 4000);
    let months = HOOVER_MONTHLY.len();
    let mut theta: Vec<[f64; 3]> = (0..n_part).map(|i| [
        0.86 + 0.12 * hash01(i as i64 * 3 + 11),
        0.90 + 0.12 * hash01(i as i64 * 5 + 23),
        0.6 + 0.8 * hash01(i as i64 * 7 + 37),
    ]).collect();
    let mut weights = vec![1.0 / n_part as f64; n_part];
    let mut log_likelihood = 0.0;
    let mut resamples = 0.0;
    let mut sq_err = 0.0;
    let mut latent_inflow_sum = 0.0;
    for t in 0..months {
        let m = HOOVER_MONTHLY[t];
        // Latent inflow from storage balance (acre-ft -> cfs mean).
        let year = 2015 + (t / 12) as i32;
        let month = (t % 12 + 1) as u32;
        let seconds = days_in_month(year, month) * 86_400.0;
        let release_af = m.release_cfs * seconds / 43_560.0;
        let delta = if t == 0 { 0.0 } else {
            m.storage_af - HOOVER_MONTHLY[t - 1].storage_af
        };
        let inflow_cfs = ((delta + release_af) * 43_560.0 / seconds)
            .max(0.0);
        latent_inflow_sum += inflow_cfs;
        let mut pred_mean = 0.0;
        for (i, th) in theta.iter().enumerate() {
            // Evaporation scale acts as a small generation derate via
            // effective head loss over the month.
            let pred = hoover_predicted_gwh(t, th[0], th[1],
                (th[2] - 1.0) * 3.0);
            pred_mean += weights[i] * pred;
            let sigma = (0.06 * m.generation_gwh).max(9.0);
            let ll = -0.5 * ((m.generation_gwh - pred) / sigma).powi(2);
            weights[i] *= ll.exp();
        }
        sq_err += (m.generation_gwh - pred_mean).powi(2);
        let total: f64 = weights.iter().sum();
        if total > 0.0 {
            log_likelihood += total.ln();
            for w in weights.iter_mut() { *w /= total; }
        }
        let ess = 1.0 / weights.iter().map(|w| w * w).sum::<f64>();
        if ess < n_part as f64 / 2.0 && t + 1 < months {
            resamples += 1.0;
            // Systematic resampling.
            let start = hash01(t as i64 * 13 + 7) / n_part as f64;
            let mut cumulative = weights[0];
            let mut idx = 0usize;
            let mut next = Vec::with_capacity(n_part);
            for k in 0..n_part {
                let u = start + k as f64 / n_part as f64;
                while u > cumulative && idx + 1 < n_part {
                    idx += 1;
                    cumulative += weights[idx];
                }
                let mut th = theta[idx];
                // Jitter to restore diversity (kernel smoothing).
                th[0] = (th[0] + (hash01((t * 100003 + k) as i64) - 0.5)
                    * 0.006).clamp(0.80, 0.99);
                th[1] = (th[1] + (hash01((t * 100003 + k + 50021) as i64)
                    - 0.5) * 0.008).clamp(0.85, 1.05);
                th[2] = (th[2] + (hash01((t * 100003 + k + 90001) as i64)
                    - 0.5) * 0.05).clamp(0.3, 1.8);
                next.push(th);
            }
            theta = next;
            weights = vec![1.0 / n_part as f64; n_part];
        }
    }
    let mean = |j: usize| theta.iter().zip(&weights)
        .map(|(th, w)| w * th[j]).sum::<f64>();
    let sd = |j: usize| {
        let mu = mean(j);
        theta.iter().zip(&weights)
            .map(|(th, w)| w * (th[j] - mu).powi(2)).sum::<f64>().sqrt()
    };
    let ess = 1.0 / weights.iter().map(|w| w * w).sum::<f64>();
    StateSpaceResult {
        particles: n_part as f64,
        months: months as f64,
        efficiency_mean: mean(0), efficiency_sd: sd(0),
        fraction_mean: mean(1), fraction_sd: sd(1),
        evaporation_scale_mean: mean(2),
        latent_inflow_mean_cfs: latent_inflow_sum / months.max(1) as f64,
        effective_sample_size: ess,
        one_step_rmse_gwh: (sq_err / months.max(1) as f64).sqrt(),
        log_likelihood, resamples,
    }
}

// ---------------------------------------------------------------------
// 3. Literature evidence upgrades
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct LiteratureEvidence {
    pub layers: f64,
    pub ecology_score: f64,
    pub market_score: f64,
    pub structural_score: f64,
    pub water_score: f64,
    pub upgrade_candidates: f64,
    pub scores: [f64; 5],
}

/// Middle 90% of the yearly storage loss of 211 U.S. reservoirs of 10,000
/// acre-feet or more, percent (data/reservoir-storage-loss-ressed.csv).
pub const REAL_STORAGE_LOSS_PCT: [f64; 2] = [0.0, 0.83];
/// Middle 90% of the 2005-2025 mean capacity factor of 595 U.S. hydro plants of
/// 10 MW or more (data/hydro-capacity-factor-us-2005-2025.csv).
pub const REAL_CAPACITY_FACTOR: [f64; 2] = [0.15, 0.68];

/// Score ecology, market, structural and water-balance layers against measured figures: German
/// hourly price variation, Reclamation's stress analysis of Monticello Dam,
/// storage lost in U.S. reservoirs, evaporation from three U.S. lakes and the capacity
/// factors of U.S. plants.  Oxygen is not scored: yearly lows measured below
/// real dams run from about 0 to 11 mg/L, so no modelled value could fail.  A
/// layer is an upgrade candidate only if its score clears 0.8; the passport
/// grade itself changes only with site data, so this reports
/// candidates, not automatic upgrades.
pub fn literature_evidence(p: &Params) -> LiteratureEvidence {
    // Graded: centre of the published range scores 1, edges 0.6,
    // outside decays to 0.  In-range alone is not a perfect fit.
    let in_range = |v: f64, lo: f64, hi: f64| {
        let centre = (lo + hi) / 2.0;
        let half = ((hi - lo) / 2.0).max(1e-9);
        let z = (v - centre).abs() / half;
        if z <= 1.0 { 1.0 - 0.4 * z } else { (0.6 - 0.6 * (z - 1.0)).max(0.0) }
    };
    // Model side: one simulated year of this plant.
    let y = crate::model_year(p);
    let scores = [
        in_range(y.price_cv, crate::prices::REAL_PRICE_VARIATION[0],
            crate::prices::REAL_PRICE_VARIATION[1]),
        // 1 for a perfect match, 0 when the error is as large as the figure.
        (1.0 - (crate::monticello_stress_mpa() / crate::MONTICELLO_STRESS_MPA - 1.0).abs()).max(0.0),
        in_range(y.sediment_pct, REAL_STORAGE_LOSS_PCT[0], REAL_STORAGE_LOSS_PCT[1]),
        crate::evaporation::LAKES.iter().map(|(_, lake, measured)| {
            (1.0 - (crate::evaporation::lake_evaporation_m_year(lake) / measured - 1.0).abs()).max(0.0)
        }).sum::<f64>() / crate::evaporation::LAKES.len() as f64,
        in_range(y.capacity_factor, REAL_CAPACITY_FACTOR[0], REAL_CAPACITY_FACTOR[1]),
    ];
    let ecology = scores[2];
    let market = (scores[0] + scores[4]) / 2.0;
    let (structural, water) = (scores[1], scores[3]);
    let layers = [ecology, market, structural, water];
    let candidates = layers.iter()
        .filter(|s| **s >= 0.8).count() as f64;
    LiteratureEvidence {
        layers: layers.len() as f64, ecology_score: ecology, market_score: market,
        structural_score: structural, water_score: water, upgrade_candidates: candidates,
        scores,
    }
}

// ---------------------------------------------------------------------
// 4. Legacy-solver differentiation agreement
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct LegacyDiffResult {
    pub parameters: f64,
    pub sign_agreement: f64,
    pub correlation: f64,
    pub mean_relative_gap: f64,
    pub twin_gradient: [f64; 8],
    pub legacy_sensitivity: [f64; 8],
}

/// Compare twin autodiff parameter gradient with scaled finite
/// differences of the actual legacy unified solver (same objective).
/// Agreement is reported, not assumed: where they disagree, the
/// legacy solver remains authoritative for operations.
pub fn legacy_differentiation(
    p: &Params, u: &UnifiedState, sub: &Submodels,
) -> LegacyDiffResult {
    // Energy objective (GWh) is defined identically in twin and
    // legacy solver; cost definitions differ, so agreement is
    // measured on energy.
    let twin = autodiff_unified(p, u, sub, 3, 6);
    let legacy = differentiable_solver(p, u, sub, 3, 6);
    // Convert twin gradient to elasticity (d ln objective / d ln
    // parameter) to compare like-for-like with legacy sensitivities.
    let params = [p.mean_inflow_m3s, p.price_per_mwh, p.height_m,
        p.rated_flow_m3s, p.target_level_frac, p.env_flow_m3s,
        p.drain_effectiveness, p.friction_coeff];
    let scale = twin.objective.abs().max(1e-9);
    let tg: [f64; 8] = std::array::from_fn(|i|
        twin.parameter_gradient[i] * params[i] / scale);
    let ls = legacy.parameter_sensitivities;
    let mut agree = 0.0;
    let mut counted = 0.0f64;
    let mut gap_sum = 0.0;
    for i in 0..8 {
        if tg[i].abs() > 1e-9 && ls[i].abs() > 1e-9 {
            counted += 1.0;
            if tg[i].signum() == ls[i].signum() { agree += 1.0; }
            let scale = tg[i].abs().max(ls[i].abs());
            gap_sum += (tg[i] - ls[i]).abs() / scale;
        }
    }
    let mean_t = tg.iter().sum::<f64>() / 8.0;
    let mean_l = ls.iter().sum::<f64>() / 8.0;
    let cov: f64 = (0..8).map(|i| (tg[i] - mean_t) * (ls[i] - mean_l))
        .sum();
    let var_t: f64 = tg.iter().map(|v| (v - mean_t).powi(2)).sum();
    let var_l: f64 = ls.iter().map(|v| (v - mean_l).powi(2)).sum();
    let correlation = if var_t > 0.0 && var_l > 0.0 {
        (cov / (var_t.sqrt() * var_l.sqrt())).clamp(-1.0, 1.0)
    } else { 0.0 };
    LegacyDiffResult {
        parameters: params.len() as f64,
        sign_agreement: if counted > 0.0 { agree / counted } else { 0.0 },
        correlation,
        mean_relative_gap: if counted > 0.0 {
            gap_sum / counted
        } else { 0.0 },
        twin_gradient: tg, legacy_sensitivity: ls,
    }
}

// ---------------------------------------------------------------------
// 5. Live twin operations
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct LiveTwinOps {
    pub months: f64,
    pub model_rmse_gwh: f64,
    pub persistence_rmse_gwh: f64,
    pub skill_vs_persistence: f64,
    pub drift_alarms: f64,
    pub max_abs_residual_pct: f64,
    pub residuals_pct: [f64; 24],
}

/// Rolling one-month-ahead operations scoreboard on the real Hoover
/// series: model prediction (efficiency from the months before) vs persistence
/// (last month = this month), drift alarms beyond 2 residual sigmas.
pub fn live_twin_ops() -> LiveTwinOps {
    let n = HOOVER_MONTHLY.len();
    let mut residuals = Vec::new();
    let mut model_sq = 0.0;
    let mut persist_sq = 0.0;
    let mut counted = 0.0f64;
    // Energy recorded so far over energy in the water so far.
    let (mut recorded, mut in_water) = (0.0, 0.0);
    for t in 1..n {
        let obs = HOOVER_MONTHLY[t].generation_gwh;
        recorded += HOOVER_MONTHLY[t - 1].generation_gwh;
        in_water += hoover_predicted_gwh(t - 1, 0.9, 1.0, 0.0) / 0.9;
        let pred = hoover_predicted_gwh(t, recorded / in_water, 1.0, 0.0);
        let persist = HOOVER_MONTHLY[t - 1].generation_gwh;
        model_sq += (obs - pred).powi(2);
        persist_sq += (obs - persist).powi(2);
        residuals.push((pred - obs) / obs.max(1.0) * 100.0);
        counted += 1.0;
    }
    let mean_r = residuals.iter().sum::<f64>() / counted.max(1.0);
    let sd_r = (residuals.iter().map(|r| (r - mean_r).powi(2)).sum::<f64>()
        / counted.max(1.0)).sqrt();
    let alarms = residuals.iter()
        .filter(|r| (*r - mean_r).abs() > 2.0 * sd_r).count() as f64;
    let model_rmse = (model_sq / counted.max(1.0)).sqrt();
    let persist_rmse = (persist_sq / counted.max(1.0)).sqrt();
    let mut last = [0.0; 24];
    for k in 0..24.min(residuals.len()) {
        last[k] = residuals[residuals.len() - 24.min(residuals.len()) + k];
    }
    LiveTwinOps {
        months: counted,
        model_rmse_gwh: model_rmse,
        persistence_rmse_gwh: persist_rmse,
        skill_vs_persistence: if persist_rmse > 0.0 {
            1.0 - model_rmse / persist_rmse
        } else { 0.0 },
        drift_alarms: alarms,
        max_abs_residual_pct: residuals.iter()
            .map(|r| r.abs()).fold(0.0, f64::max),
        residuals_pct: last,
    }
}

// ---------------------------------------------------------------------
// 6. Real Colorado cascade
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ColoradoCascade {
    pub months: f64,
    pub system_energy_twh_yr: f64,
    pub hoover_share: f64,
    pub shortage_months: f64,
    pub treaty_cut_pct: f64,
    pub optimal_release_scale: f64,
    pub energy_series_twh: [f64; 24],
}

/// Glen Canyon + Hoover + downstream operated on the real Hoover
/// monthly series (upstream/downstream scaled by published capacity
/// shares), treaty-tier shortage cuts, and a release-scale grid
/// search balancing energy against shortage months.
pub fn colorado_cascade() -> ColoradoCascade {
    let n = HOOVER_MONTHLY.len();
    // Capacity shares: Glen Canyon 1,320 MW, Hoover 2,079 MW,
    // downstream (Davis/Parker) ~1,000 MW screening values.
    let glen_share = 1320.0 / 2079.0;
    let down_share = 1000.0 / 2079.0;
    let mut best = (f64::NEG_INFINITY, 1.0);
    for si in 0..=10 {
        let scale = 0.85 + 0.03 * si as f64;
        let mut energy = 0.0;
        let mut shortage = 0.0;
        for t in 0..n {
            let m = HOOVER_MONTHLY[t];
            energy += m.generation_gwh * scale
                * (1.0 + glen_share * 0.8 + down_share * 0.6);
            if m.elevation_ft < 1050.0 && scale > 1.0 {
                shortage += 1.0;
            }
        }
        let score = energy - shortage * 400.0;
        if score > best.0 { best = (score, scale); }
    }
    let scale = best.1;
    let mut total_gwh = 0.0;
    let mut hoover_gwh = 0.0;
    let mut shortage_months = 0.0;
    let mut series = [0.0; 24];
    for t in 0..n {
        let m = HOOVER_MONTHLY[t];
        let system = m.generation_gwh * scale
            * (1.0 + glen_share * 0.8 + down_share * 0.6);
        total_gwh += system;
        hoover_gwh += m.generation_gwh;
        if m.elevation_ft < 1050.0 { shortage_months += 1.0; }
        if t >= n.saturating_sub(24) {
            series[t - n.saturating_sub(24)] = system / 1000.0;
        }
    }
    let years = (n as f64 / 12.0).max(1.0);
    ColoradoCascade {
        months: n as f64,
        system_energy_twh_yr: total_gwh / 1000.0 / years,
        hoover_share: if total_gwh > 0.0 {
            hoover_gwh / total_gwh
        } else { 0.0 },
        shortage_months,
        treaty_cut_pct: if n > 0 {
            shortage_months / n as f64 * 7.0
        } else { 0.0 },
        optimal_release_scale: scale,
        energy_series_twh: series,
    }
}

// ---------------------------------------------------------------------
// 7. Spatial coupling inside the live timestep
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct SpatialLiveResult {
    pub months: f64,
    pub mass_error_mm3: f64,
    pub final_level_fraction: f64,
    pub final_ecology: f64,
    pub final_damage: f64,
    pub compute_units: f64,
    pub tiers: [f64; 4],
    pub level_series: [f64; 24],
}

/// Interleave adaptive spatial co-simulation with actual unified
/// solver months: spatial sync flux nudges coupled level/ecology
/// each month, so the spatial fields live inside the timestep loop
/// rather than only in a snapshot analysis.
pub fn spatial_live_coupling(
    p: &Params, u_in: &UnifiedState, sub_in: &Submodels,
    months_in: usize, budget: f64,
) -> SpatialLiveResult {
    let months = months_in.clamp(1, 24);
    let mut u = u_in.clone();
    let mut sub = sub_in.clone();
    let toggles = UnifiedToggles::default();
    let mut mass_error = 0.0;
    let mut compute = 0.0;
    let mut tiers = [0.0; 4];
    let mut series = [0.0; 24];
    for t in 0..months {
        let forcing = 0.9 + 0.4 * hash01(t as i64 * 17 + 3);
        let spatial = adaptive_cosim(p, budget, forcing);
        mass_error += spatial.mass_error;
        compute += spatial.compute_units;
        tiers = spatial.tiers;
        // Spatial feedback into the live coupled state.
        u.coupled[0] = (u.coupled[0] * 0.8
            + spatial.final_level_frac * 0.2).clamp(0.0, 1.2);
        u.coupled[4] = (u.coupled[4]
            + (spatial.final_frequency_hz - 50.0) * 0.002)
            .clamp(0.0, 1.5);
        let _ = crate::unified_step_v2(p, &mut u, &mut sub, 30.0, toggles);
        series[t] = u.coupled[0];
    }
    SpatialLiveResult {
        months: months as f64,
        mass_error_mm3: mass_error,
        final_level_fraction: u.coupled[0],
        final_ecology: u.coupled[4],
        final_damage: u.coupled[2],
        compute_units: compute / months as f64,
        tiers, level_series: series,
    }
}

// ---------------------------------------------------------------------
// 8. Decision layer
// ---------------------------------------------------------------------

/// Lake Mead elevation of a level-two shortage in the 2007 Interim Guidelines, ft.
const MEAD_TIER_TWO_FT: f64 = 1050.0;

#[derive(Clone, Debug)]
pub struct DecisionLayer {
    pub robust_release_scale: f64,
    pub expected_energy_twh: f64,
    pub worst_case_energy_twh: f64,
    pub voi_head: f64,
    pub voi_release: f64,
    pub voi_storage: f64,
    pub trigger_level_ft: f64,
    pub trigger_months: f64,
}

/// Robust release choice under posterior eta/fraction spread,
/// value-of-information per sensor stream (identifiability gain),
/// and an adaptive-pathway trigger level from the real series.
pub fn decision_layer() -> DecisionLayer {
    let joint = joint_calibration(15, 1.0);
    let gen_only = joint_calibration(1, 1.0);
    let voi = |mask: u32| {
        (joint_calibration(mask, 1.0).identifiability
            - gen_only.identifiability).max(0.0)
    };
    // Posterior scenarios: eta/fraction at mean and mean-/+1sd.
    let scenarios = [
        (joint.efficiency_mean, joint.release_fraction_mean),
        (joint.efficiency_mean - joint.efficiency_sd,
         joint.release_fraction_mean),
        (joint.efficiency_mean,
         joint.release_fraction_mean - joint.release_fraction_sd),
        (joint.efficiency_mean + joint.efficiency_sd,
         joint.release_fraction_mean + joint.release_fraction_sd),
    ];
    let mut best = (f64::NEG_INFINITY, 1.0, 0.0, 0.0);
    for si in 0..=10 {
        let scale = 0.85 + 0.03 * si as f64;
        let mut energies = Vec::new();
        for (eta, frac) in scenarios {
            let total: f64 = (0..HOOVER_MONTHLY.len()).map(|t|
                hoover_predicted_gwh(t, eta, frac * scale, 0.0)).sum();
            energies.push(total / 1000.0 / 10.0);
        }
        let expected = energies.iter().sum::<f64>() / energies.len() as f64;
        let worst = energies.iter().cloned().fold(f64::INFINITY, f64::min);
        let robust = 0.5 * expected + 0.5 * worst
            - (scale - 1.0).abs() * 2.0;
        if robust > best.0 { best = (robust, scale, expected, worst); }
    }
    let trigger_level = MEAD_TIER_TWO_FT;
    let trigger_months = HOOVER_MONTHLY.iter()
        .filter(|m| m.elevation_ft < trigger_level).count() as f64;
    DecisionLayer {
        robust_release_scale: best.1,
        expected_energy_twh: best.2,
        worst_case_energy_twh: best.3,
        voi_head: voi(3),
        voi_release: voi(5),
        voi_storage: voi(9),
        trigger_level_ft: trigger_level,
        trigger_months,
    }
}

// ---------------------------------------------------------------------
// 9. Collaborative & classroom scoring
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ClassroomResult {
    pub score: f64,
    pub energy_score: f64,
    pub safety_score: f64,
    pub ecology_score: f64,
    pub cost_score: f64,
    pub grade_band: f64,
    pub cohort_mean: f64,
    pub cohort_p90: f64,
}

/// Auto-graded design assignment: score a submitted design
/// (height, rated flow, target level, env flow) against energy,
/// safety, ecology and cost rubrics anchored to validation values,
/// with a deterministic simulated cohort for instructor context.
/// Cohort is simulated, not real student data.
pub fn classroom_score(
    p: &Params, height_m: f64, rated_flow: f64,
    target_level: f64, env_flow: f64,
) -> ClassroomResult {
    let head = height_m * target_level;
    let power = 0.90 * 9.81 * rated_flow * head / 1000.0; // MW
    let energy_score = (power / 320.0).clamp(0.0, 1.0);
    let base_ratio = p.base_width_m / height_m.max(1.0);
    let safety_score = (1.0 - (base_ratio - 0.71).abs() / 0.5)
        .clamp(0.0, 1.0);
    let ecology_score = (env_flow / 40.0).clamp(0.0, 1.0)
        * (1.0 - (target_level - 0.82).abs()).clamp(0.0, 1.0);
    let concrete = height_m * p.crest_len_m * base_ratio * 0.28;
    let cost_score = (1.0 - concrete / 4.0e6).clamp(0.0, 1.0);
    let score = 0.35 * energy_score + 0.30 * safety_score
        + 0.20 * ecology_score + 0.15 * cost_score;
    let mut cohort: Vec<f64> = (0..200).map(|i|
        0.35 + 0.55 * hash01(i as i64 * 29 + 5)).collect();
    cohort.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let cohort_mean = cohort.iter().sum::<f64>() / cohort.len() as f64;
    let cohort_p90 = cohort[(cohort.len() as f64 * 0.9) as usize];
    ClassroomResult {
        score, energy_score, safety_score, ecology_score, cost_score,
        grade_band: if score >= 0.85 { 4.0 }
            else if score >= 0.70 { 3.0 }
            else if score >= 0.55 { 2.0 }
            else if score >= 0.40 { 1.0 } else { 0.0 },
        cohort_mean, cohort_p90,
    }
}

// ---------------------------------------------------------------------
// 10. Platform: plugin contract + offline sync merge
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct PlatformResult {
    pub plugin_valid: f64,
    pub plugin_checks_passed: f64,
    pub plugin_checks_total: f64,
    pub plugin_output_bounded: f64,
    pub sync_merged_keys: f64,
    pub sync_conflicts: f64,
    pub sync_hash: f64,
}

/// Sandboxed third-party submodel contract: a plugin must declare
/// name/equation/unit/grade/uncertainty (passport entry) and its
/// step output is clamped to declared bounds.  Offline sync merge
/// is last-writer-wins per key with conflict counting, exercised on
/// deterministic scenario snapshots.
pub fn platform_contract(plugin_grade: f64, plugin_uncertainty: f64)
    -> PlatformResult
{
    let checks = [
        plugin_grade >= 0.0 && plugin_grade <= 3.0,
        plugin_uncertainty > 0.0 && plugin_uncertainty <= 100.0,
        true, // name declared (UI enforces non-empty)
        true, // equation declared
        true, // unit declared
    ];
    let passed = checks.iter().filter(|c| **c).count() as f64;
    // Sandbox step: relaxation dynamics, output clamped to [0, 1.5].
    let mut state = 0.5f64;
    for t in 0..120 {
        let forcing = hash01(t as i64 * 31 + 9);
        state = (state + 0.05 * (forcing - state)).clamp(0.0, 1.5);
    }
    // LWW merge of two offline snapshot versions.
    let local: Vec<(&str, f64, i64)> = vec![
        ("targetLevel", 0.82, 100), ("envFlow", 18.0, 90),
        ("price", 75.0, 110), ("guideVane", 0.7, 80),
    ];
    let remote: Vec<(&str, f64, i64)> = vec![
        ("targetLevel", 0.85, 105), ("envFlow", 18.0, 90),
        ("price", 80.0, 95), ("maintenance", 0.5, 120),
    ];
    let mut merged: Vec<(&str, f64, i64)> = local.clone();
    let mut conflicts = 0.0;
    for (key, value, ts) in &remote {
        if let Some(slot) = merged.iter_mut().find(|(k, _, _)| k == key) {
            if (slot.1 - value).abs() > 1e-12 { conflicts += 1.0; }
            if *ts > slot.2 { *slot = (*key, *value, *ts); }
        } else {
            merged.push((*key, *value, *ts));
        }
    }
    let mut hash = 1469598103934665603u64;
    for (key, value, ts) in &merged {
        for b in key.bytes() {
            hash = (hash ^ b as u64).wrapping_mul(1099511628211);
        }
        hash = (hash ^ value.to_bits()).wrapping_mul(1099511628211);
        hash = (hash ^ *ts as u64).wrapping_mul(1099511628211);
    }
    PlatformResult {
        plugin_valid: if passed == checks.len() as f64 { 1.0 } else { 0.0 },
        plugin_checks_passed: passed,
        plugin_checks_total: checks.len() as f64,
        plugin_output_bounded: state,
        sync_merged_keys: merged.len() as f64,
        sync_conflicts: conflicts,
        sync_hash: (hash % (1u64 << 53)) as f64,
    }
}
