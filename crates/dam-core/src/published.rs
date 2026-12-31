//! Fourteen published data sets, reduced by `scripts/reduce-published-records.py`
//! and `scripts/reduce-more-records.py`.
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

// ---------- Six more sets, reduced by scripts/reduce-more-records.py ----------

fn geometric_mean(v: &[f64]) -> f64 { mean(&v.iter().map(|x| x.ln()).collect::<Vec<_>>()).exp() }
/// Two values further apart than this many standard errors of one differ (95%).
fn visible_change(error: f64) -> f64 { Z95 * 2f64.sqrt() * error }

// ---------- Drone survey ----------

const DRONE: &str = include_str!("../../../data/drone-survey-error.csv");
/// Marker counts flown at 50, 75 and 116 m alike.
const COMMON_MARKERS: [f64; 6] = [5.0, 7.0, 11.0, 13.0, 19.0, 40.0];
const ENOUGH_MARKERS: f64 = 7.0;

#[derive(Debug, Default)]
pub struct DroneSurvey {
    pub surveys: f64,
    /// Smallest and largest error without markers, m.
    pub bare_low: f64,
    pub bare_high: f64,
    /// Typical error with 3 markers, and with 7 or more, cm.
    pub few: f64,
    pub enough: f64,
    /// Smallest rise or fall between two such surveys that is no error, cm.
    pub visible: f64,
    /// Typical factor by which a left-out flight height is missed.
    pub miss_markers: f64,
    pub miss_guess: f64,
    /// Error in cm at `COMMON_MARKERS`, for 50, 75 and 116 m.
    pub curves: Vec<f64>,
}

pub fn drone_survey() -> DroneSurvey {
    let all: Vec<[f64; 3]> = rows(DRONE).iter().map(|r| [num(r[0]), num(r[1]), num(r[3])]).collect();
    let pick = |f: &dyn Fn(&[f64; 3]) -> bool| all.iter().filter(|x| f(x)).map(|x| x[2]).collect::<Vec<_>>();
    let bare = pick(&|x| x[1] == 0.0);
    let enough = geometric_mean(&pick(&|x| x[1] >= ENOUGH_MARKERS));
    let (mut by_markers, mut by_guess) = (vec![], vec![]);
    for x in &all {
        let same = pick(&|y| y[0] != x[0] && y[1] == x[1]);
        if same.is_empty() { continue; }
        by_markers.push((x[2] / geometric_mean(&same)).ln().powi(2));
        by_guess.push((x[2] / geometric_mean(&pick(&|y| y[0] != x[0]))).ln().powi(2));
    }
    DroneSurvey {
        surveys: all.len() as f64,
        bare_low: bare.iter().copied().fold(f64::INFINITY, f64::min),
        bare_high: bare.iter().copied().fold(0.0, f64::max),
        few: 100.0 * geometric_mean(&pick(&|x| x[1] == 3.0)),
        enough: 100.0 * enough,
        visible: 100.0 * visible_change(enough),
        miss_markers: mean(&by_markers).sqrt().exp(),
        miss_guess: mean(&by_guess).sqrt().exp(),
        curves: [50.0, 75.0, 116.0].iter().flat_map(|h| COMMON_MARKERS.iter()
            .map(|m| 100.0 * geometric_mean(&pick(&|x| x[0] == *h && x[1] == *m))).collect::<Vec<_>>()).collect(),
    }
}

// ---------- Clear satellite views ----------

const VIEWS: &str = include_str!("../../../data/satellite-clear-views.csv");
const MONTHS: usize = 12;

#[derive(Debug, Default)]
pub struct SatelliteViews {
    pub lakes: f64,
    /// Middle lake: days between passes, and between clear passes.
    pub days_pass: f64,
    pub days_clear: f64,
    /// Longest wait for a clear view in two years, days: middle and worst lake.
    pub wait_middle: f64,
    pub wait_worst: f64,
    /// Months without any clear view, %.
    pub blind_months: f64,
    /// Typical miss of a month's clear share in 2024, points.
    pub miss_month: f64,
    pub miss_lake: f64,
    pub miss_all: f64,
    /// Clear share of the passes, %, per lake in the order of the file.
    pub clear: Vec<f64>,
}

pub fn satellite_views() -> SatelliteViews {
    let v: Vec<[f64; 3]> = rows(VIEWS).iter().map(|r| [num(r[3]), num(r[4]), num(r[5])]).collect();
    let share = |m: &[[f64; 3]]| 100.0 * m.iter().map(|x| x[1]).sum::<f64>() / m.iter().map(|x| x[0]).sum::<f64>();
    let lakes: Vec<&[[f64; 3]]> = v.chunks(2 * MONTHS).collect();
    let everywhere = mean(&lakes.iter().map(|l| share(&l[..MONTHS])).collect::<Vec<_>>());
    let (mut seen, mut month, mut lake, mut all) = (vec![], vec![], vec![], vec![]);
    for l in &lakes {
        for m in 0..MONTHS {
            if l[m][0] == 0.0 || l[MONTHS + m][0] == 0.0 { continue; }
            seen.push(share(&l[MONTHS + m..=MONTHS + m]));
            month.push(share(&l[m..=m]));
            lake.push(share(&l[..MONTHS]));
            all.push(everywhere);
        }
    }
    let days = 731.0; // 2023 and 2024
    let between = |k: usize| lakes.iter().map(|l| days / l.iter().map(|x| x[k]).sum::<f64>()).collect::<Vec<_>>();
    let waits: Vec<f64> = lakes.iter().map(|l| l.iter().map(|x| x[2]).fold(0.0, f64::max)).collect();
    SatelliteViews {
        lakes: lakes.len() as f64,
        days_pass: quantile(&between(0), 0.5),
        days_clear: quantile(&between(1), 0.5),
        wait_middle: quantile(&waits, 0.5),
        wait_worst: quantile(&waits, 1.0),
        blind_months: 100.0 * v.iter().filter(|x| x[1] == 0.0).count() as f64 / v.len() as f64,
        miss_month: rmse(&seen, &month),
        miss_lake: rmse(&seen, &lake),
        miss_all: rmse(&seen, &all),
        clear: lakes.iter().map(|l| share(l)).collect(),
    }
}

// ---------- Quantum gravimeter ----------

const GRAVITY: &str = include_str!("../../../data/quantum-gravity-days.csv");
/// Pull of a wide sheet of water 1 mm deep, nm/s²: 2 pi G x 1000 kg/m³ x 1 mm.
const MM_OF_WATER: f64 = 2.0 * std::f64::consts::PI * 6.6743e-11 * 1000.0 * 1e-3 * 1e9;
/// Days averaged at the start and end of the first run.
const END_DAYS: usize = 5;

#[derive(Debug, Default)]
pub struct QuantumGravity {
    /// Days of the first run, and its typical difference between the instruments, nm/s².
    pub days: f64,
    pub error: f64,
    /// The same for "gravity does not change".
    pub error_guess: f64,
    /// Smallest change of stored water that shows, mm.
    pub visible_mm: f64,
    /// Rise over the run seen by each instrument, as mm of water; rain in that time.
    pub rise_quantum: f64,
    pub rise_steady: f64,
    pub rain: f64,
    /// Second run: days, typical difference, and drift between the two, nm/s² a day.
    pub later_days: f64,
    pub later_error: f64,
    pub later_drift: f64,
    pub quantum: Vec<f64>,
    pub steady: Vec<f64>,
}

pub fn quantum_gravity() -> QuantumGravity {
    let all = rows(GRAVITY);
    // The instrument was stopped in January and started again in February.
    let (first, later): (Vec<_>, Vec<_>) = all.iter().partition(|r| r[0] < "2020-01-31");
    let column = |v: &[&Vec<&str>], k: usize| v.iter().map(|r| num(r[k])).collect::<Vec<f64>>();
    // Only changes compare: the two do not share a zero.
    let level = |v: Vec<f64>| { let m = mean(&v); v.iter().map(|x| x - m).collect::<Vec<f64>>() };
    let (q, s) = (level(column(&first, 2)), level(column(&first, 3)));
    let (ql, sl) = (level(column(&later, 2)), level(column(&later, 3)));
    let n = q.len();
    let rise = |v: &[f64]| mean(&v[n - END_DAYS..]) - mean(&v[..END_DAYS]);
    let error = rmse(&q, &s);
    let apart: Vec<f64> = ql.iter().zip(&sl).map(|(a, b)| a - b).collect();
    // The second run lies in one month, so the day of the month will do.
    let x: Vec<Vec<f64>> = later.iter().map(|r| vec![1.0, num(&r[0][8..])]).collect();
    QuantumGravity {
        days: n as f64,
        error,
        error_guess: rmse(&s, &vec![0.0; n]),
        visible_mm: visible_change(error) / MM_OF_WATER,
        rise_quantum: rise(&q) / MM_OF_WATER,
        rise_steady: rise(&s) / MM_OF_WATER,
        rain: rise(&column(&first, 4)),
        later_days: later.len() as f64,
        later_error: rmse(&ql, &sl),
        later_drift: least_squares(&x, &apart, 0.0)[1],
        quantum: q,
        steady: s,
    }
}

// ---------- Bat boxes ----------

const BATS: &str = include_str!("../../../data/bat-boxes.csv");
pub const BOXES: [&str; 3] = ["gable", "colony", "flat"];
const BOX_AGES: [&str; 2] = ["new", "old"];

#[derive(Debug, Default)]
pub struct BatBoxes {
    pub boxes: f64,
    pub squares: f64,
    /// Boxes with bats, %.
    pub used: f64,
    /// Use against the average box of the same 2 km square, per type.
    pub against_neighbours: [f64; 3],
    /// The same for boxes five years old and more.
    pub old_against_neighbours: f64,
    /// Typical miss of the share in a square left out, points.
    pub miss_type_age: f64,
    pub miss_average: f64,
    /// Share with bats, %: new then old boxes per type.
    pub share: Vec<f64>,
}

pub fn bat_boxes() -> BatBoxes {
    struct Cell { square: usize, kind: usize, old: usize, boxes: f64, used: f64 }
    let cells: Vec<Cell> = rows(BATS).iter().map(|r| Cell {
        square: num(r[0]) as usize,
        kind: BOXES.iter().position(|b| *b == r[1]).unwrap_or(0),
        old: BOX_AGES.iter().position(|a| *a == r[2]).unwrap_or(0),
        boxes: num(r[3]), used: num(r[4]),
    }).collect();
    let rate = |f: &dyn Fn(&Cell) -> bool| {
        let (b, u) = cells.iter().filter(|c| f(c)).fold((0.0, 0.0), |a, c| (a.0 + c.boxes, a.1 + c.used));
        if b > 0.0 { u / b } else { f64::NAN }
    };
    let squares = cells.iter().map(|c| c.square).max().unwrap_or(0);
    let local: Vec<f64> = (0..=squares).map(|s| rate(&|c| c.square == s)).collect();
    // Seen over expected, if every box of a square were used alike.
    let against = |f: &dyn Fn(&Cell) -> bool| {
        let (seen, expected) = cells.iter().filter(|c| f(c))
            .fold((0.0, 0.0), |a, c| (a.0 + c.used, a.1 + c.boxes * local[c.square]));
        seen / expected
    };
    let (mut miss, mut miss_average, mut weight) = (0.0, 0.0, 0.0);
    for s in 1..=squares {
        let average = rate(&|c| c.square != s);
        let own: Vec<&Cell> = cells.iter().filter(|c| c.square == s).collect();
        let boxes: f64 = own.iter().map(|c| c.boxes).sum();
        let forecast = own.iter().map(|o| {
            let r = rate(&|c| c.square != s && c.kind == o.kind && c.old == o.old);
            o.boxes * if r.is_nan() { average } else { r }
        }).sum::<f64>() / boxes;
        miss += boxes * (forecast - local[s]).powi(2);
        miss_average += boxes * (average - local[s]).powi(2);
        weight += boxes;
    }
    BatBoxes {
        boxes: weight,
        squares: squares as f64,
        used: 100.0 * rate(&|_| true),
        against_neighbours: std::array::from_fn(|k| against(&|c| c.kind == k)),
        old_against_neighbours: against(&|c| c.old == 1),
        miss_type_age: 100.0 * (miss / weight).sqrt(),
        miss_average: 100.0 * (miss_average / weight).sqrt(),
        share: (0..2).flat_map(|a| (0..3).map(move |k| (k, a)))
            .map(|(k, a)| 100.0 * rate(&|c| c.kind == k && c.old == a)).collect(),
    }
}

// ---------- Printed concrete ----------

const PRINTED: &str = include_str!("../../../data/printed-concrete-strength.csv");
/// Test and direction. In the fourth the bending pulls the layers apart.
const DIRECTIONS: [(&str, &str); 6] = [("compression", "u"), ("compression", "v"), ("compression", "w"),
    ("bending", "u.w"), ("bending", "v.u"), ("bending", "w.u")];
const ACROSS_LAYERS: usize = 3;

#[derive(Debug, Default)]
pub struct PrintedConcrete {
    /// Printed over cast strength, average of the contributions, per direction, %.
    pub strength: [f64; 6],
    /// Contributions, lowest and highest, bending across the layers.
    pub contributions: f64,
    pub lowest: f64,
    pub highest: f64,
    /// Spread between specimens of one batch, %: cast, and printed across the layers.
    pub spread_cast: f64,
    pub spread_printed: f64,
    /// Strength across the layers after a long pause over that without, %, and pairs.
    pub after_pause: f64,
    pub pauses: f64,
    /// Typical miss for a contribution left out, points of cast strength.
    pub miss_average: f64,
    pub miss_same: f64,
    pub ordered: Vec<f64>,
}

pub fn printed_concrete() -> PrintedConcrete {
    let all = rows(PRINTED);
    let find = |test: &str, who: &str, direction: &str, process: &str| all.iter()
        .find(|r| r[0] == test && r[1] == who && r[2] == direction && r[3] == process);
    let ratios = |(test, direction): (&str, &str)| all.iter()
        .filter(|r| r[0] == test && r[2] == direction && r[3] == "usual")
        .filter_map(|r| find(test, r[1], "cast", "usual").map(|c| 100.0 * num(r[5]) / num(c[5]))).collect::<Vec<f64>>();
    let mut across = ratios(DIRECTIONS[ACROSS_LAYERS]);
    across.sort_by(f64::total_cmp);
    let (test, weak) = DIRECTIONS[ACROSS_LAYERS];
    let pause: Vec<f64> = all.iter().filter(|r| r[0] == test && r[2] == weak && r[3] == "delayed")
        .filter_map(|r| find(test, r[1], weak, "usual").map(|u| num(r[5]) / num(u[5]))).collect();
    let spread = |direction: &str| quantile(&all.iter().filter(|r| r[0] == test && r[2] == direction && r[3] == "usual")
        .map(|r| 100.0 * num(r[6]) / num(r[5])).collect::<Vec<_>>(), 0.5);
    let n = across.len() as f64;
    let total: f64 = across.iter().sum();
    let others: Vec<f64> = across.iter().map(|x| (total - x) / (n - 1.0)).collect();
    PrintedConcrete {
        strength: DIRECTIONS.map(|d| mean(&ratios(d))),
        contributions: n,
        lowest: across[0],
        highest: across[across.len() - 1],
        spread_cast: spread("cast"),
        spread_printed: spread(weak),
        after_pause: 100.0 * mean(&pause),
        pauses: pause.len() as f64,
        miss_average: rmse(&across, &others),
        miss_same: rmse(&across, &vec![100.0; across.len()]),
        ordered: across,
    }
}

// ---------- Safety steps on record ----------

const STEPS: &str = include_str!("../../../data/dam-safety-steps.csv");
pub const OWNERS: [&str; 5] = ["Federal", "State", "Public Utility", "Local Government", "Private"];

#[derive(Debug, Default)]
pub struct SafetySteps {
    pub dams: f64,
    /// Share of the dams with a known interval that were inspected in time, or not
    /// even within twice the interval, %.
    pub in_time: f64,
    pub very_late: f64,
    /// Share of all dams, %: emergency plan, published rating.
    pub plan: f64,
    pub rated: f64,
    /// Share of the rated dams that are satisfactory or fair, %.
    pub sound: f64,
    /// Share of all dams with a timely inspection, a plan and such a rating, %.
    pub all_three: f64,
    /// Rated poor or worse, %: inspected in time, and late.
    pub poor_in_time: f64,
    pub poor_late: f64,
    /// Poor late dams over the number expected from the rate in the same state.
    pub late_against_state: f64,
    pub by_owner: Vec<f64>,
}

pub fn safety_steps() -> SafetySteps {
    let all: Vec<(&str, &str, Vec<f64>)> = rows(STEPS).into_iter()
        .map(|r| (r[0], r[1], r[2..].iter().map(|x| num(x)).collect())).collect();
    let sum = |k: usize| all.iter().map(|r| r.2[k]).sum::<f64>();
    let owner = |o: &str, k: usize| all.iter().filter(|r| r.1 == o).map(|r| r.2[k]).sum::<f64>();
    let state = |s: &str, k: usize| all.iter().filter(|r| r.0 == s).map(|r| r.2[k]).sum::<f64>();
    let expected: f64 = all.iter().map(|r| {
        let (poor, sound) = (state(r.0, 8) + state(r.0, 10), state(r.0, 9) + state(r.0, 11));
        if poor + sound > 0.0 { (r.2[8] + r.2[9]) * poor / (poor + sound) } else { 0.0 }
    }).sum();
    SafetySteps {
        dams: sum(0),
        in_time: 100.0 * sum(2) / sum(1),
        very_late: 100.0 * sum(3) / sum(1),
        plan: 100.0 * sum(4) / sum(0),
        rated: 100.0 * sum(5) / sum(0),
        sound: 100.0 * sum(6) / sum(5),
        all_three: 100.0 * sum(7) / sum(0),
        poor_in_time: 100.0 * sum(10) / (sum(10) + sum(11)),
        poor_late: 100.0 * sum(8) / (sum(8) + sum(9)),
        late_against_state: sum(8) / expected,
        by_owner: OWNERS.iter().map(|o| 100.0 * owner(o, 7) / owner(o, 0)).collect(),
    }
}
