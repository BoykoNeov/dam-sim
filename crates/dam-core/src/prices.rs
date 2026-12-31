//! Hourly electricity prices as multiples of the annual average price.
//!
//! The spot profile is fitted to German day-ahead prices in 2019, 2021, 2023
//! and 2025 and tested against 2020, 2022, 2024 and 2026, which played no part
//! in the fit. Source: Bundesnetzagentur | SMARD.de (CC BY 4.0), reduced by
//! scripts/fetch-smard-prices.py to data/german-hourly-price-statistics-2019-2026.csv.

use crate::{hash01, Params};
use std::sync::OnceLock;

pub const HOURS: usize = 8760;

/// Lowest and highest yearly variation (standard deviation over mean) of the
/// real hourly price, 2019-2026.
pub const REAL_PRICE_VARIATION: [f64; 2] = [0.41, 0.76];

// Mean of the four fitting years, as fractions of the annual mean price.
const SUMMER: [f64; 24] = [0.018, -0.044, -0.077, -0.096, -0.087, -0.033, 0.128,
    0.237, 0.197, 0.039, -0.111, -0.206, -0.297, -0.379, -0.405, -0.343, -0.234,
    -0.027, 0.209, 0.436, 0.458, 0.326, 0.211, 0.081];
const WINTER: [f64; 24] = [-0.214, -0.268, -0.299, -0.321, -0.307, -0.236, -0.049,
    0.163, 0.248, 0.168, 0.068, 0.011, -0.043, -0.075, -0.044, 0.043, 0.151, 0.328,
    0.391, 0.33, 0.153, 0.01, -0.037, -0.172];
const WEEKEND_DROP: f64 = 0.280;
const WINTER_MINUS_SUMMER: f64 = 0.200;
const SLOW_SD: f64 = 0.231; // fuel-price drift over months
const DAILY_SD: f64 = 0.311; // weather and wind from day to day
const DAILY_AUTOCORRELATION: f64 = 0.505;
const HOURLY_SD: f64 = 0.242;

fn gauss(seed: i64) -> f64 {
    (-2.0 * hash01(seed).max(1e-9).ln()).sqrt()
        * (std::f64::consts::TAU * hash01(seed + 7_000_003)).cos()
}

/// Shift and scale to mean 0 and the given standard deviation, so that the one
/// deterministic year carries the fitted spread whatever the seeds are.
fn standardise(v: &mut [f64], sd: f64) {
    let n = v.len() as f64;
    let mean = v.iter().sum::<f64>() / n;
    let spread = (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt().max(1e-12);
    for x in v.iter_mut() { *x = (*x - mean) / spread * sd; }
}

struct Profile { hourly: Vec<f64>, cumulative: Vec<f64> }
impl Profile {
    fn new(mut hourly: Vec<f64>) -> Self {
        let mean = hourly.iter().sum::<f64>() / hourly.len() as f64;
        let mut cumulative = vec![0.0];
        for x in hourly.iter_mut() {
            *x /= mean;
            cumulative.push(cumulative[cumulative.len() - 1] + *x);
        }
        Profile { hourly, cumulative }
    }
    /// Sum of the first `n` hours, repeating the year.
    fn sum_to(&self, n: usize) -> f64 {
        (n / HOURS) as f64 * self.cumulative[HOURS] + self.cumulative[n % HOURS]
    }
}

fn time_of_use() -> &'static Profile {
    static P: OnceLock<Profile> = OnceLock::new();
    P.get_or_init(|| Profile::new((0..HOURS).map(|h| {
        // Evening peak, night trough.
        let hour = (h % 24) as f64;
        1.0 + 0.55 * (-((hour - 19.0) / 3.0).powi(2)).exp()
            - 0.35 * (-((hour - 3.0) / 3.0).powi(2)).exp()
    }).collect()))
}

fn spot() -> &'static Profile {
    static P: OnceLock<Profile> = OnceLock::new();
    P.get_or_init(|| {
        let days = HOURS / 24;
        let mut slow: Vec<f64> = (0..days).map(|d| {
            let x = d as f64 / 30.0;
            let (k, f) = (x.floor() as i64, x.fract());
            let s = f * f * (3.0 - 2.0 * f);
            gauss(40_000 + k) * (1.0 - s) + gauss(40_001 + k) * s
        }).collect();
        standardise(&mut slow, SLOW_SD);
        let mut z = 0.0;
        let mut daily: Vec<f64> = (0..days as i64).map(|d| {
            z = DAILY_AUTOCORRELATION * z
                + (1.0 - DAILY_AUTOCORRELATION.powi(2)).sqrt() * gauss(50_000 + d);
            z
        }).collect();
        standardise(&mut daily, DAILY_SD);
        Profile::new((0..HOURS).map(|h| {
            let (d, hour) = (h / 24, h % 24);
            let summer = (90..273).contains(&d);
            let level = (slow[d] + daily[d]).exp()
                * (1.0 + if summer { -0.5 } else { 0.5 } * WINTER_MINUS_SUMMER
                    - if d % 7 >= 5 { WEEKEND_DROP } else { 0.0 });
            level + if summer { SUMMER[hour] } else { WINTER[hour] }
                + HOURLY_SD * gauss(60_000 + h as i64)
        }).collect())
    })
}

fn profile(p: &Params) -> Option<&'static Profile> {
    match p.tiers.economics {
        0 | 1 => None,
        2 => Some(time_of_use()),
        _ => Some(spot()),
    }
}

/// Mean price ($/MWh) over a step that starts at `time_days`. Every tier
/// averages to `price_per_mwh` over a year.
pub fn mean_price(p: &Params, time_days: f64, dt_days: f64) -> f64 {
    let Some(profile) = profile(p) else { return p.price_per_mwh };
    let start = (time_days.max(0.0) * 24.0 + 1e-6).floor() as usize % HOURS;
    let hours = ((dt_days * 24.0).round() as usize).max(1);
    p.price_per_mwh * (profile.sum_to(start + hours) - profile.sum_to(start)) / hours as f64
}

/// One year of hourly spot prices, as multiples of their mean.
pub fn spot_year() -> &'static [f64] { &spot().hourly }

/// Standard deviation over mean.
pub fn variation(prices: &[f64]) -> f64 {
    let n = prices.len() as f64;
    let mean = prices.iter().sum::<f64>() / n;
    (prices.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n).sqrt() / mean.abs().max(1e-9)
}
