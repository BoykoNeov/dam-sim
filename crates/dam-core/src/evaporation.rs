//! Lake evaporation from a daily heat balance of the surface water.
//!
//! Sunshine warms the water; it loses heat by long-wave radiation, evaporation
//! and contact with the air. Evaporation grows with wind and with how dry the
//! air is: E = f(u) (e_water - e_air). Radiation follows FAO Irrigation and
//! Drainage Paper 56; the wind factor f(u) is Sweers (1976) as modified by
//! McJannet et al. (2008), in the form given by McMahon et al. (2013),
//! doi:10.5194/hess-17-1331-2013, supplement equation S11.24.

use crate::Params;
use std::cell::RefCell;
use std::f64::consts::TAU;

/// Assumed depth of the surface water that warms and cools with the seasons, m.
/// Shallower lakes mix to the bottom.
pub const MIXED_DEPTH_M: f64 = 15.0;
/// Half the difference between the warmest and coldest day, C, as in the snow model.
const SEASON_C: f64 = 9.0;
const STEFAN_BOLTZMANN: f64 = 5.67e-8; // W/m2/K4
const LATENT_HEAT: f64 = 2.45e6; // J/kg
const PSYCHROMETRIC: f64 = 0.066; // kPa/K
const DAY_S: f64 = 86_400.0;

/// The yearly climate that evaporation depends on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LakeClimate {
    pub air_temp_c: f64,
    pub humidity: f64,      // mean relative humidity, 0..1
    pub wind_m_s: f64,      // mean, 10 m above the water
    pub sunshine: f64,      // sunshine hours over daylight hours, 0..1
    pub latitude_deg: f64,
    pub area_km2: f64,
    pub depth_m: f64,       // mean
}
impl LakeClimate {
    pub fn of(p: &Params) -> Self {
        let area = p.area_full_km2.max(0.01);
        LakeClimate {
            air_temp_c: p.air_temp_c, humidity: p.humidity, wind_m_s: p.wind_m_s,
            sunshine: p.sunshine, latitude_deg: p.latitude_deg,
            area_km2: area, depth_m: p.storage_max_mm3 / area,
        }
    }
}

/// Saturation vapour pressure, kPa (FAO-56 equation 11).
pub fn saturation_kpa(t_c: f64) -> f64 { 0.6108 * (17.27 * t_c / (t_c + 237.3)).exp() }

/// Sunshine at the top of the atmosphere, daily mean W/m2 (FAO-56 equation 21).
pub fn extraterrestrial_w_m2(latitude_deg: f64, doy: f64) -> f64 {
    let lat = latitude_deg.clamp(-89.0, 89.0).to_radians();
    let angle = TAU * (doy + 1.0) / 365.0;
    let decl = 0.409 * (angle - 1.39).sin();
    let sunset = (-lat.tan() * decl.tan()).clamp(-1.0, 1.0).acos();
    1367.0 / std::f64::consts::PI * (1.0 + 0.033 * angle.cos())
        * (sunset * lat.sin() * decl.sin() + lat.cos() * decl.cos() * sunset.sin())
}

/// Evaporation (mm) and surface water temperature (C) for each day of a year.
fn solve(c: &LakeClimate) -> Vec<(f64, f64)> {
    let humidity = c.humidity.clamp(0.05, 1.0);
    // S11.24, MJ/m2/day/kPa to W/m2/kPa.
    let wind = (5.0 / c.area_km2.max(0.01)).powf(0.05)
        * (3.80 + 1.57 * c.wind_m_s.max(0.0)) * 1e6 / DAY_S;
    let heat = 4.18e6 * c.depth_m.clamp(0.5, MIXED_DEPTH_M) / DAY_S; // W/m2 per K/day
    // The warm season is half a year later south of the equator.
    let warmest = if c.latitude_deg < 0.0 { 17.5 } else { 200.0 };
    let clearness = 0.25 + 0.5 * c.sunshine.clamp(0.0, 1.0); // FAO-56 equation 35
    let mut water = c.air_temp_c.max(0.0);
    let mut year = Vec::with_capacity(365);
    for day in 0..365 * 3 {
        let doy = (day % 365) as f64;
        let air = c.air_temp_c + SEASON_C * ((doy - warmest) / 365.0 * TAU).cos();
        let vapour = humidity * saturation_kpa(air);
        let kelvin = air + 273.15;
        let sun = 0.92 * clearness * extraterrestrial_w_m2(c.latitude_deg, doy);
        // Net long-wave loss at air temperature, FAO-56 equation 39.
        let longwave = STEFAN_BOLTZMANN * kelvin.powi(4) * (0.34 - 0.14 * vapour.sqrt())
            * (1.35 * clearness / 0.75 - 0.35);
        let radiative = 4.0 * 0.97 * STEFAN_BOLTZMANN * kelvin.powi(3);
        let latent = wind * (saturation_kpa(water) - vapour);
        let gain = sun - longwave - latent - (radiative + wind * PSYCHROMETRIC) * (water - air);
        let slope = 4098.0 * saturation_kpa(water) / (water + 237.3).powi(2);
        water = (water + gain / (heat + radiative + wind * (slope + PSYCHROMETRIC))).max(0.0);
        if day >= 365 * 2 {
            let latent = wind * (saturation_kpa(water) - vapour);
            year.push((latent.max(0.0) * DAY_S / LATENT_HEAT, water));
        }
    }
    year
}

thread_local! {
    // The last climates solved, so that a time step costs a table look-up.
    static SOLVED: RefCell<Vec<(LakeClimate, Vec<(f64, f64)>)>> = const { RefCell::new(Vec::new()) };
}
fn with_year<T>(c: &LakeClimate, read: impl Fn(&[(f64, f64)]) -> T) -> T {
    SOLVED.with(|cell| {
        let mut solved = cell.borrow_mut();
        if let Some(k) = solved.iter().position(|(key, _)| key == c) {
            return read(&solved[k].1);
        }
        if solved.len() >= 8 { solved.remove(0); }
        let year = solve(c);
        let result = read(&year);
        solved.push((*c, year));
        result
    })
}

/// Evaporation on a day of the year, mm.
pub fn evaporation_mm_day(p: &Params, doy: f64) -> f64 {
    let day = doy.rem_euclid(365.0) as usize;
    with_year(&LakeClimate::of(p), |y| y[day.min(364)].0)
}
/// Evaporation over a year, m.
pub fn evaporation_m_year(p: &Params) -> f64 { lake_evaporation_m_year(&LakeClimate::of(p)) }
pub fn lake_evaporation_m_year(c: &LakeClimate) -> f64 {
    with_year(c, |y| y.iter().map(|d| d.0).sum::<f64>() / 1000.0)
}

/// Lakes with daily weather and measured evaporation, reduced to yearly means
/// (data/lake-evaporation-usgs.csv): Lake Mead 2010-2012 (USGS SIR 2013-5229),
/// Reedy Lake 2001-2019 and Lake Okeechobee 2012-2019, both in Florida. Lake
/// Mead's sunshine is the Las Vegas normal; the other two follow from measured
/// solar radiation.
pub const LAKES: [(&str, LakeClimate, f64); 3] = [
    ("Lake Mead", LakeClimate { air_temp_c: 21.8, humidity: 0.39, wind_m_s: 4.1, sunshine: 0.85,
        latitude_deg: 36.1, area_km2: 350.0, depth_m: 50.0 }, (2.074 + 1.881) / 2.0),
    ("Reedy Lake", LakeClimate { air_temp_c: 22.4, humidity: 0.74, wind_m_s: 2.4, sunshine: 0.58,
        latitude_deg: 28.4, area_km2: 0.54, depth_m: 5.0 }, 1.51),
    ("Lake Okeechobee", LakeClimate { air_temp_c: 24.4, humidity: 0.80, wind_m_s: 4.8, sunshine: 0.63,
        latitude_deg: 26.9, area_km2: 1900.0, depth_m: 2.7 }, 1.84),
];
