//! Eight published data sets, reduced by `scripts/reduce-published-records.py`.
//!
//! The tables are read from `data/` when the crate is built. Sources and
//! licences are in `data/README.md`. Each result stands next to a simple guess.

use crate::records::{least_squares, mean, quantile, rmse, sd};

/// Normal 95% range in standard errors.
const Z95: f64 = 1.96;
/// Student 95% range for 19 degrees of freedom (20 years).
const T95_20_YEARS: f64 = 2.093;

fn rows(csv: &str) -> Vec<Vec<&str>> { csv.lines().skip(1).map(|l| l.split(',').collect()).collect() }
fn num(s: &str) -> f64 { s.parse().unwrap_or(f64::NAN) }

pub const SPECIES: [&str; 2] = ["chinook", "steelhead"];

// ---------- Fish hauled around the dams ----------

const RETURNS: &str = include_str!("../../../data/snake-river-fish-returns.csv");
const PASSAGE: &str = include_str!("../../../data/columbia-adult-fish-passage.csv");

/// Yearly (young fish, adults back) for a species and route.
fn counts(csv: &str, species: &str, route: &str) -> Vec<(f64, f64)> {
    rows(csv).iter().filter(|r| r[0] == species && r[2] == route).map(|r| (num(r[3]), num(r[4]))).collect()
}
fn pooled(v: &[(f64, f64)]) -> f64 {
    v.iter().map(|x| x.1).sum::<f64>() / v.iter().map(|x| x.0).sum::<f64>()
}

#[derive(Debug, Default)]
pub struct TrapHaul {
    /// Share of young fish that came back as adults, %, over all years.
    pub back_hauled: [f64; 2],
    pub back_river: [f64; 2],
    /// Typical yearly ratio of the two and its 95% range.
    pub ratio: [f64; 2],
    pub ratio_low: [f64; 2],
    pub ratio_high: [f64; 2],
    pub years: f64,
    pub years_better: [f64; 2],
    /// Points fewer adults hauled as young fish get from Bonneville to McNary.
    pub passage_loss: [f64; 2],
    pub ratio_by_year: Vec<f64>,
}

/// Do young fish carried past the Snake River dams come back more often?
pub fn trap_haul() -> TrapHaul {
    let mut t = TrapHaul::default();
    for (k, species) in SPECIES.iter().enumerate() {
        let (hauled, river) = (counts(RETURNS, species, "hauled"), counts(RETURNS, species, "river"));
        // Each year counts once: years differ far more than chance explains.
        let logs: Vec<f64> = hauled.iter().zip(&river).map(|(h, r)| (h.1 / h.0 / (r.1 / r.0)).ln()).collect();
        let n = logs.len() as f64;
        let error = sd(&logs) / (n - 1.0).sqrt() * T95_20_YEARS;
        t.back_hauled[k] = 100.0 * pooled(&hauled);
        t.back_river[k] = 100.0 * pooled(&river);
        t.ratio[k] = mean(&logs).exp();
        t.ratio_low[k] = (mean(&logs) - error).exp();
        t.ratio_high[k] = (mean(&logs) + error).exp();
        t.years = n;
        t.years_better[k] = logs.iter().filter(|x| **x > 0.0).count() as f64;
        t.passage_loss[k] = 100.0 * (pooled(&counts(PASSAGE, species, "river")) - pooled(&counts(PASSAGE, species, "hauled")));
        t.ratio_by_year.extend(logs.iter().map(|x| x.exp()));
    }
    t
}

// ---------- Counting tagged fish ----------

/// Dams passed after Bonneville: The Dalles, John Day, McNary.
const DAMS_PASSED: f64 = 3.0;
/// Margin asked of a yearly count, as a share.
const WANTED_MARGIN: f64 = 0.03;
/// Years used before the first forecast.
const FIRST_FORECAST: usize = 10;

#[derive(Debug, Default)]
pub struct PitCounts {
    /// Adults seen at Bonneville that were seen again at McNary, %.
    pub passage: [f64; 2],
    /// The same for one dam and its reservoir, %.
    pub per_dam: [f64; 2],
    /// Spread between years, points: recorded, and what chance alone gives.
    pub spread: [f64; 2],
    pub chance: [f64; 2],
    /// Error of next year's forecast, points: mean of the past, and last year.
    pub error_mean: [f64; 2],
    pub error_last: [f64; 2],
    pub tags_needed: [f64; 2],
    pub years: f64,
    pub by_year: Vec<f64>,
}

pub fn pit_counts() -> PitCounts {
    let mut p = PitCounts::default();
    for (k, species) in SPECIES.iter().enumerate() {
        let all: Vec<(f64, f64)> = counts(PASSAGE, species, "river").iter()
            .zip(counts(PASSAGE, species, "hauled")).map(|(a, b)| (a.0 + b.0, a.1 + b.1)).collect();
        let share: Vec<f64> = all.iter().map(|x| x.1 / x.0).collect();
        let whole = pooled(&all);
        p.passage[k] = 100.0 * whole;
        p.per_dam[k] = 100.0 * whole.powf(1.0 / DAMS_PASSED);
        p.spread[k] = 100.0 * sd(&share);
        p.chance[k] = 100.0 * mean(&all.iter().map(|x| whole * (1.0 - whole) / x.0).collect::<Vec<_>>()).sqrt();
        let later = &share[FIRST_FORECAST..];
        let past: Vec<f64> = (FIRST_FORECAST..share.len()).map(|t| mean(&share[..t])).collect();
        p.error_mean[k] = 100.0 * rmse(later, &past);
        p.error_last[k] = 100.0 * rmse(later, &share[FIRST_FORECAST - 1..share.len() - 1]);
        p.tags_needed[k] = whole * (1.0 - whole) * (Z95 / WANTED_MARGIN).powi(2);
        p.years = share.len() as f64;
        p.by_year.extend(share.iter().map(|x| 100.0 * x));
    }
    p
}

// ---------- Radar rain against gauges ----------

const RADAR: &str = include_str!("../../../data/radar-against-gauge-sums.csv");

#[derive(Debug)]
pub struct RadarRain {
    pub pairs: f64,
    /// Typical error on the pairs left out, mm.
    pub error_raw: f64,
    pub error_factor: f64,
    pub error_line: f64,
    pub error_average: f64,
    /// Gauge total over radar total.
    pub factor: f64,
    /// Slope and offset of gauge on radar.
    pub slope: f64,
    pub offset: f64,
    /// Gauge over radar in the group with least and most radar rain.
    pub lightest: f64,
    pub heaviest: f64,
    pub radar_mean: Vec<f64>,
    pub gauge_mean: Vec<f64>,
}

pub fn radar_rain() -> RadarRain {
    let table = rows(RADAR);
    let sums = |half: &str| {
        let mut s = [0.0; 6]; // pairs, r, g, r2, g2, rg
        for r in table.iter().filter(|r| r[1] == half) {
            for (a, x) in s.iter_mut().zip(&r[2..]) { *a += num(x); }
        }
        s
    };
    let (f, t) = (sums("fit"), sums("test"));
    let factor = f[2] / f[1];
    let slope = (f[0] * f[5] - f[1] * f[2]) / (f[0] * f[3] - f[1] * f[1]);
    let offset = (f[2] - slope * f[1]) / f[0];
    // Typical error of the forecast a + b * radar on the other half.
    let error = |a: f64, b: f64| ((t[4] + a * a * t[0] + b * b * t[3] - 2.0 * a * t[2] - 2.0 * b * t[5]
        + 2.0 * a * b * t[1]) / t[0]).sqrt();
    let groups: Vec<(f64, f64)> = table.chunks(2).map(|p| {
        let s = |k: usize| num(p[0][k]) + num(p[1][k]);
        (s(3) / s(2), s(4) / s(2))
    }).collect();
    let ratio = |g: &(f64, f64)| g.1 / g.0;
    RadarRain {
        pairs: f[0] + t[0], error_raw: error(0.0, 1.0), error_factor: error(0.0, factor), error_line: error(offset, slope),
        error_average: error(f[2] / f[0], 0.0), factor, slope, offset,
        lightest: ratio(&groups[0]), heaviest: ratio(&groups[groups.len() - 1]),
        radar_mean: groups.iter().map(|g| g.0).collect(), gauge_mean: groups.iter().map(|g| g.1).collect(),
    }
}

// ---------- Water held back by driftwood ----------

const WOOD: &str = include_str!("../../../data/wood-jam-backwater.csv");

#[derive(Debug)]
pub struct LargeWood {
    pub tests_small: f64,
    pub tests_large: f64,
    /// Average error, %: on the small model, on the large one, and of a guess.
    pub error_small: f64,
    pub error_large: f64,
    pub error_guess: f64,
    /// Powers of flow speed (Froude number), wood volume, looseness, fines.
    pub powers: [f64; 4],
    pub scale: f64,
    pub observed: Vec<f64>,
    pub predicted: Vec<f64>,
}

/// Fit the rise on the 1:30 model, predict the 1:6 model.
pub fn large_wood() -> LargeWood {
    let table: Vec<Vec<f64>> = rows(WOOD).iter().map(|r| r.iter().map(|x| num(x)).collect()).collect();
    let line = |r: &[f64]| vec![1.0, r[1].ln(), r[2].ln(), r[3].ln(), (1.0 + 9.0 * r[4]).ln()];
    let part = |scale: f64| table.iter().filter(|r| r[0] == scale).collect::<Vec<_>>();
    let (small, large) = (part(30.0), part(6.0));
    let logs: Vec<f64> = small.iter().map(|r| r[5].ln()).collect();
    let w = least_squares(&small.iter().map(|r| line(r)).collect::<Vec<_>>(), &logs, 0.0);
    let predict = |r: &[f64]| line(r).iter().zip(&w).map(|(a, b)| a * b).sum::<f64>().exp();
    let error = |part: &[&Vec<f64>], f: &dyn Fn(&[f64]) -> f64|
        100.0 * mean(&part.iter().map(|r| (f(r) / r[5] - 1.0).abs()).collect::<Vec<_>>());
    let guess = mean(&logs).exp();
    let mut order = large.clone();
    order.sort_by(|a, b| a[5].total_cmp(&b[5]));
    LargeWood {
        tests_small: small.len() as f64, tests_large: large.len() as f64,
        error_small: error(&small, &predict), error_large: error(&large, &predict), error_guess: error(&large, &|_| guess),
        powers: [w[1], w[2], w[3], w[4]], scale: w[0].exp(),
        observed: order.iter().map(|r| r[5]).collect(), predicted: order.iter().map(|r| predict(r)).collect(),
    }
}

// ---------- Concrete with less clinker ----------

const LC3: &str = include_str!("../../../data/lc3-strength-ratios.csv");
const AGES: [f64; 4] = [3.0, 7.0, 28.0, 90.0];

#[derive(Debug)]
pub struct Lc3 {
    /// Strength over plain cement at 3, 7, 28 and 90 days, mixes with about
    /// half the clinker, each paper counted once.
    pub strength: [f64; 4],
    pub papers: [f64; 4],
    pub weakest: f64,
    pub strongest: f64,
    /// Clinker saved in those mixes, for one kilogram of binder and for the
    /// same 28-day strength.
    pub clinker_saved: f64,
    pub saved_per_strength: f64,
    /// Error of the 28-day ratio for a paper left out, points.
    pub error_curve: f64,
    pub error_same: f64,
    pub error_clinker: f64,
    /// Fitted 28-day ratio for clinker 20% to 100% of plain cement.
    pub curve: Vec<f64>,
}

pub fn lc3() -> Lc3 {
    let table = rows(LC3);
    let half: Vec<&Vec<&str>> = table.iter().filter(|r| (0.4..0.6).contains(&num(r[3]))).collect();
    let mut papers: Vec<&str> = table.iter().map(|r| r[0]).collect();
    papers.dedup();
    let by_paper = |age: f64, column: usize| -> Vec<f64> {
        papers.iter().filter_map(|p| {
            let v: Vec<f64> = half.iter().filter(|r| r[0] == *p && num(r[1]) == age).map(|r| num(r[column])).collect();
            (!v.is_empty()).then(|| mean(&v))
        }).collect()
    };
    let at = AGES.map(|a| by_paper(a, 5));
    let month: Vec<(&str, f64, f64)> = table.iter().filter(|r| num(r[1]) == 28.0).map(|r| (r[0], num(r[4]), num(r[5]))).collect();
    // Strength is 1 with all the clinker; the bend is fitted.
    let features = |x: f64| vec![1.0 - x, (1.0 - x).powi(2)];
    let fit = |left_out: &str| {
        let used: Vec<_> = month.iter().filter(|m| m.0 != left_out).collect();
        least_squares(&used.iter().map(|m| features(m.1)).collect::<Vec<_>>(),
            &used.iter().map(|m| m.2 - 1.0).collect::<Vec<_>>(), 0.0)
    };
    let value = |w: &[f64], x: f64| 1.0 + features(x).iter().zip(w).map(|(a, b)| a * b).sum::<f64>();
    let real: Vec<f64> = month.iter().map(|m| 100.0 * m.2).collect();
    let error = |p: Vec<f64>| rmse(&real, &p);
    let all = fit("");
    let clinker = mean(&by_paper(28.0, 4));
    Lc3 {
        strength: [mean(&at[0]), mean(&at[1]), mean(&at[2]), mean(&at[3])], papers: at.each_ref().map(|v| v.len() as f64),
        weakest: quantile(&at[2], 0.0), strongest: quantile(&at[2], 1.0),
        clinker_saved: 1.0 - clinker, saved_per_strength: 1.0 - clinker / mean(&at[2]),
        error_curve: error(month.iter().map(|m| 100.0 * value(&fit(m.0), m.1)).collect()),
        error_same: error(vec![100.0; month.len()]), error_clinker: error(month.iter().map(|m| 100.0 * m.1).collect()),
        curve: (0..=8).map(|k| value(&all, 0.2 + 0.1 * k as f64)).collect(),
    }
}

// ---------- Soil water from cosmic-ray neutrons ----------

const SOIL: &str = include_str!("../../../data/neutron-soil-moisture-campaigns.csv");

/// Water by mass that slows the neutrons (Desilets et al. 2010).
fn water_from_count(share_of_dry: f64) -> f64 { 0.0808 / (share_of_dry - 0.372) - 0.115 }
fn count_from_water(water: f64) -> f64 { 0.0808 / (water + 0.115) + 0.372 }

#[derive(Debug)]
pub struct Neutrons {
    pub stations: f64,
    pub checks: f64,
    /// Middle station's error, m3 of water per m3 of soil.
    pub error_counter: f64,
    pub error_guess: f64,
    pub worst_counter: f64,
    pub stations_better: f64,
    pub counter: Vec<f64>,
    pub guess: Vec<f64>,
}

/// Set each counter on its first day of soil samples, check it on later days.
pub fn neutrons() -> Neutrons {
    let table = rows(SOIL);
    let mut names: Vec<&str> = table.iter().map(|r| r[0]).collect();
    names.dedup();
    let (mut counter, mut guess, mut checks) = (vec![], vec![], 0.0);
    for name in &names {
        let days: Vec<[f64; 4]> = table.iter().filter(|r| r[0] == *name)
            .map(|r| [num(r[3]), num(r[4]), num(r[5]), num(r[6])]).collect();
        let first = days[0];
        let dry_count = first[2] / count_from_water(first[3] + first[1]);
        let real: Vec<f64> = days[1..].iter().map(|d| d[3] * d[0]).collect();
        let read: Vec<f64> = days[1..].iter().map(|d| (water_from_count(d[2] / dry_count) - d[1]).max(0.0) * d[0]).collect();
        counter.push(rmse(&real, &read));
        guess.push(rmse(&real, &vec![first[3] * first[0]; real.len()]));
        checks += real.len() as f64;
    }
    Neutrons {
        stations: names.len() as f64, checks, error_counter: quantile(&counter, 0.5), error_guess: quantile(&guess, 0.5),
        worst_counter: quantile(&counter, 1.0),
        stations_better: counter.iter().zip(&guess).filter(|(a, b)| a < b).count() as f64, counter, guess,
    }
}

// ---------- Ancient dams ----------

const ROMAN: &str = include_str!("../../../data/roman-dams.csv");
/// Assumed weight of old stonework over that of water.
const STONEWORK: f64 = 2.2;
/// Assumed grip of a wall on its bed.
const GRIP: f64 = 0.7;
/// Assumed weight of loose rock fill over that of water.
const ROCK_FILL: f64 = 1.8;
/// Sadd el-Kafara, Egypt, about 2650 BC, m: height, base width, crest width.
const KAFARA: [f64; 3] = [14.0, 98.0, 56.0];

#[derive(Debug)]
pub struct AncientDams {
    pub walls: f64,
    /// Walls too thin to hold a full lake by weight alone.
    pub too_thin: f64,
    /// The same among walls listed as propped by buttresses.
    pub propped: f64,
    pub propped_too_thin: f64,
    /// Thickness over height that is just enough.
    pub needed: f64,
    /// Push needed to slide Sadd el-Kafara over the push of a full lake.
    pub kafara_margin: f64,
    pub height: Vec<f64>,
    pub thickness: Vec<f64>,
}

/// Each wall as a plain upright block with a full lake and no earth behind it.
pub fn ancient_dams() -> AncientDams {
    let of_type = |kind: &str| -> Vec<(f64, f64)> {
        rows(ROMAN).iter().filter(|r| r[5] == kind).map(|r| (num(r[2]), num(r[3]))).collect()
    };
    let (walls, propped) = (of_type("gravity"), of_type("buttress"));
    // Tipping about the toe, and sliding; the larger thickness rules.
    let needed = (1.0 / (3.0 * STONEWORK)).sqrt().max(1.0 / (2.0 * GRIP * STONEWORK));
    let thin = |w: &&(f64, f64)| w.1 / w.0 < needed;
    let [h, base, crest] = KAFARA;
    AncientDams {
        walls: walls.len() as f64, too_thin: walls.iter().filter(thin).count() as f64,
        propped: propped.len() as f64, propped_too_thin: propped.iter().filter(thin).count() as f64, needed,
        kafara_margin: GRIP * ROCK_FILL * (base + crest) / 2.0 * h / (h * h / 2.0),
        height: walls.iter().map(|w| w.0).collect(), thickness: walls.iter().map(|w| w.1).collect(),
    }
}

// ---------- Who lives near risky dams ----------

const PEOPLE: &str = include_str!("../../../data/people-near-dams.csv");
/// "Near" in this comparison, km from the dam.
const NEAR_KM: f64 = 5.0;

#[derive(Debug)]
pub struct PeopleNearDams {
    /// Million people within 5 km of a high-hazard dam in poor condition, and of any high-hazard dam.
    pub near_poor: f64,
    pub near_high: f64,
    /// Share with low income, %: near a poor dam, and everybody else.
    pub low_income_near: f64,
    pub low_income_rest: f64,
    /// Share not white non-Hispanic, %.
    pub minority_near: f64,
    pub minority_rest: f64,
    /// Number near a poor dam over the number expected from the rest of the same state.
    pub low_income_in_state: f64,
    pub minority_in_state: f64,
    pub states: f64,
    /// Shares by distance band (0-2, 2-5, 5-10, 10-25, over 25 km).
    pub low_income_by_distance: Vec<f64>,
    pub minority_by_distance: Vec<f64>,
}

pub fn people_near_dams() -> PeopleNearDams {
    let table = rows(PEOPLE);
    type Sum = [f64; 4]; // people, not white non-Hispanic, income known, low income
    let sum = |keep: &dyn Fn(&[&str]) -> bool| -> Sum {
        let mut s = [0.0; 4];
        for r in table.iter().filter(|r| keep(r)) {
            for (a, x) in s.iter_mut().zip(&r[3..]) { *a += num(x); }
        }
        s
    };
    const POOR: &str = "high_hazard_poor_condition";
    let near = sum(&|r| r[0] == POOR && num(r[2]) < NEAR_KM);
    let rest = sum(&|r| r[0] == POOR && num(r[2]) >= NEAR_KM);
    let high = sum(&|r| r[0] == "high_hazard" && num(r[2]) < NEAR_KM);
    let mut states: Vec<&str> = table.iter().filter(|r| r[0] == POOR).map(|r| r[1]).collect();
    states.sort_unstable();
    states.dedup();
    let (mut seen, mut expected, mut used) = ([0.0; 2], [0.0; 2], 0.0);
    for s in states {
        let a = sum(&|r| r[0] == POOR && r[1] == s && num(r[2]) < NEAR_KM);
        let b = sum(&|r| r[0] == POOR && r[1] == s && num(r[2]) >= NEAR_KM);
        if a[0] == 0.0 || b[0] == 0.0 { continue; }
        seen = [seen[0] + a[3], seen[1] + a[1]];
        expected = [expected[0] + a[2] * b[3] / b[2], expected[1] + a[0] * b[1] / b[0]];
        used += 1.0;
    }
    let bands = [0.0, 2.0, 5.0, 10.0, 25.0].map(|k| sum(&|r| r[0] == POOR && num(r[2]) == k));
    let low = |s: &Sum| 100.0 * s[3] / s[2];
    let minority = |s: &Sum| 100.0 * s[1] / s[0];
    PeopleNearDams {
        near_poor: near[0] / 1e6, near_high: high[0] / 1e6, low_income_near: low(&near), low_income_rest: low(&rest),
        minority_near: minority(&near), minority_rest: minority(&rest),
        low_income_in_state: seen[0] / expected[0], minority_in_state: seen[1] / expected[1], states: used,
        low_income_by_distance: bands.iter().map(low).collect(), minority_by_distance: bands.iter().map(minority).collect(),
    }
}
