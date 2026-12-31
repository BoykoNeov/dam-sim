//! Methods tried on recorded months of Hoover Dam and Grand Coulee.
//!
//! Everything is fitted to 2015-2021 and judged on 2022-2024, next to a simple
//! guess, so that a method that does not help shows it. Random starts are
//! repeated and the middle (median) result is reported, not the best one.

use crate::evidence::{days_in_month, HOOVER_MONTHLY};
use crate::transfer::{COULEE_MONTHLY, COULEE_TAILWATER_FT};
use crate::{step, Params, State};

/// January 2015 to December 2021.
pub const FIT_MONTHS: usize = 84;
const CFS_TO_M3S: f64 = 0.028_316_846_592;
const M3_PER_ACRE_FOOT: f64 = 1_233.481_84;
/// Normal level of the river just below Hoover Dam, ft.
const HOOVER_TAILWATER_FT: f64 = 639.8;

// ---------- Small numerical tools ----------

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn gauss(&mut self) -> f64 {
        (-2.0 * self.next().max(1e-300).ln()).sqrt() * (std::f64::consts::TAU * self.next()).cos()
    }
    fn below(&mut self, n: usize) -> usize { ((self.next() * n as f64) as usize).min(n - 1) }
}

pub(crate) fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len().max(1) as f64 }
pub(crate) fn sd(v: &[f64]) -> f64 {
    let m = mean(v);
    (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len().max(1) as f64).sqrt()
}
pub(crate) fn rmse(a: &[f64], b: &[f64]) -> f64 {
    (a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>() / a.len().max(1) as f64).sqrt()
}
/// Mean absolute error in percent of the observed value.
pub(crate) fn percent_error(observed: &[f64], predicted: &[f64]) -> f64 {
    100.0 * observed.iter().zip(predicted).map(|(o, p)| (p - o).abs() / o).sum::<f64>()
        / observed.len().max(1) as f64
}
/// Value at a fraction of the sorted list.
pub(crate) fn quantile(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    s[((s.len() - 1) as f64 * q).round() as usize]
}
fn dot(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x, y)| x * y).sum() }

/// Solve A x = b by elimination with row exchange.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for i in 0..n {
        let best = (i..n).max_by(|x, y| a[*x][i].abs().total_cmp(&a[*y][i].abs())).unwrap_or(i);
        a.swap(i, best);
        b.swap(i, best);
        if a[i][i].abs() < 1e-14 { a[i][i] = 1e-14; }
        for r in i + 1..n {
            let f = a[r][i] / a[i][i];
            if f == 0.0 { continue; }
            for c in i..n { a[r][c] -= f * a[i][c]; }
            b[r] -= f * b[i];
        }
    }
    for i in (0..n).rev() {
        let s: f64 = (i + 1..n).map(|c| a[i][c] * b[c]).sum();
        b[i] = (b[i] - s) / a[i][i];
    }
    b
}
/// Least squares with a penalty on large weights (`ridge` = 0: ordinary).
pub(crate) fn least_squares(x: &[Vec<f64>], y: &[f64], ridge: f64) -> Vec<f64> {
    let n = x[0].len();
    let mut a = vec![vec![0.0; n]; n];
    let mut b = vec![0.0; n];
    for (row, t) in x.iter().zip(y) {
        for i in 0..n {
            for j in 0..n { a[i][j] += row[i] * row[j]; }
            b[i] += row[i] * t;
        }
    }
    for (i, row) in a.iter_mut().enumerate() { row[i] += ridge; }
    solve(a, b)
}

/// Lower triangular factor of a symmetric positive matrix.
fn cholesky(a: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = a.len();
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let s = a[i][j] - dot(&l[i][..j], &l[j][..j]);
            l[i][j] = if i == j { s.max(1e-12).sqrt() } else { s / l[j][j] };
        }
    }
    l
}
fn forward(l: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; b.len()];
    for i in 0..b.len() { y[i] = (b[i] - dot(&l[i][..i], &y[..i])) / l[i][i]; }
    y
}
fn backward(l: &[Vec<f64>], y: &[f64]) -> Vec<f64> {
    let n = y.len();
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let s: f64 = (i + 1..n).map(|k| l[k][i] * x[k]).sum();
        x[i] = (y[i] - s) / l[i][i];
    }
    x
}

// ---------- The records ----------

/// One month of a dam: level (ft), release (m3/s) and generation (GWh a day).
#[derive(Clone, Copy, Debug)]
struct Month { level: f64, release: f64, daily_gwh: f64, days: f64 }

fn days(t: usize) -> f64 { days_in_month(2015 + (t / 12) as i32, (t % 12 + 1) as u32) }

fn hoover() -> Vec<Month> {
    HOOVER_MONTHLY.iter().enumerate().map(|(t, m)| Month {
        level: m.elevation_ft, release: m.release_cfs * CFS_TO_M3S,
        daily_gwh: m.generation_gwh / days(t), days: days(t),
    }).collect()
}
/// `None` for the five months whose recorded volumes are plainly wrong.
fn coulee() -> Vec<Option<Month>> {
    COULEE_MONTHLY.iter().enumerate().map(|(t, m)| (m.release_cfs >= 10_000.0).then(|| Month {
        level: m.elevation_ft, release: m.release_cfs * CFS_TO_M3S,
        daily_gwh: m.generation_gwh / days(t), days: days(t),
    })).collect()
}
/// Energy a day (GWh) in the falling water, before any loss.
fn water_energy(m: &Month, tailwater_ft: f64) -> f64 {
    9.81 * m.release * (m.level - tailwater_ft) * 0.3048 * 24.0 / 1e6
}
/// Net inflow to Lake Mead (m3/s, after evaporation and withdrawals) between the
/// middle of the month before and the middle of month `t`, from the water balance.
fn mead_inflow() -> Vec<f64> {
    let m = hoover();
    (1..m.len()).map(|t| {
        let stored = (HOOVER_MONTHLY[t].storage_af - HOOVER_MONTHLY[t - 1].storage_af) * M3_PER_ACRE_FOOT;
        let half = |k: usize| m[k].days * 43_200.0;
        (stored + m[t - 1].release * half(t - 1) + m[t].release * half(t)) / (half(t - 1) + half(t))
    }).collect()
}
/// What is left after taking off each calendar month's own average.
fn without_season(v: &[f64], month: &[usize]) -> Vec<f64> {
    let mut average = [0.0; 12];
    for (k, a) in average.iter_mut().enumerate() {
        let own: Vec<f64> = v.iter().zip(month).filter(|(_, m)| **m == k).map(|(x, _)| *x).collect();
        *a = mean(&own);
    }
    v.iter().zip(month).map(|(x, m)| x - average[*m]).collect()
}
/// Best single efficiency for the fitting months, by least squares.
fn fitted_efficiency(m: &[Month]) -> f64 {
    let e: Vec<f64> = m.iter().map(|x| water_energy(x, HOOVER_TAILWATER_FT)).collect();
    let g: Vec<f64> = m.iter().map(|x| x.daily_gwh).collect();
    dot(&e, &g) / dot(&e, &e)
}

// ---------- 1. Echo-state network ----------

#[derive(Clone, Debug)]
pub struct EchoStateResult {
    pub rmse: f64, pub rmse_last_month: f64, pub rmse_season: f64,
    pub best_network: f64, pub worst_network: f64, pub networks: f64,
    pub observed: Vec<f64>, pub predicted: Vec<f64>,
}
/// Next month's net inflow to Lake Mead from a random recurrent network whose
/// output weights alone are fitted.
pub fn echo_state() -> EchoStateResult {
    const NEURONS: usize = 40;
    const NETWORKS: usize = 11;
    const WARM_UP: usize = 12;
    let q = mead_inflow(); // q[k] is month k + 1
    let fit = FIT_MONTHS - 1;
    let (centre, spread) = (mean(&q[..fit]), sd(&q[..fit]));
    let z: Vec<f64> = q.iter().map(|v| (v - centre) / spread).collect();
    let season = |k: usize| {
        let a = std::f64::consts::TAU * ((k + 1) % 12) as f64 / 12.0;
        (a.sin(), a.cos())
    };
    let run = |seed: u64| -> Vec<f64> {
        let mut r = Rng(seed * 7919 + 17);
        let mut w: Vec<Vec<f64>> = (0..NEURONS).map(|_| (0..NEURONS)
            .map(|_| if r.next() < 0.2 { r.gauss() } else { 0.0 }).collect()).collect();
        let w_in: Vec<[f64; 4]> = (0..NEURONS).map(|_| std::array::from_fn(|_| 0.5 * r.gauss())).collect();
        // Scale to a spectral radius of about 0.8 (growth over many steps).
        let mut v = vec![1.0; NEURONS];
        let mut growth = 0.0;
        for k in 0..200 {
            let next: Vec<f64> = w.iter().map(|row| dot(row, &v)).collect();
            let size = dot(&next, &next).sqrt().max(1e-12);
            if k >= 100 { growth += size.ln() / 100.0; }
            v = next.iter().map(|x| x / size).collect();
        }
        let scale = 0.8 / f64::exp(growth);
        for row in w.iter_mut() { for x in row.iter_mut() { *x *= scale; } }
        // The state after month k predicts month k + 1.
        let mut s = vec![0.0; NEURONS];
        let states: Vec<Vec<f64>> = (0..z.len() - 1).map(|k| {
            let (sin, cos) = season(k + 1);
            s = (0..NEURONS).map(|i| 0.5 * s[i] + 0.5 * (dot(&w[i], &s)
                + dot(&w_in[i], &[z[k], sin, cos, 1.0])).tanh()).collect();
            let mut row = s.clone();
            row.extend([z[k], sin, cos, 1.0]);
            row
        }).collect();
        // The penalty is chosen on the last two fitting years, never on the test.
        let (hold, end) = (fit - 24, fit);
        let score = |ridge: f64| {
            let c = least_squares(&states[WARM_UP..hold - 1], &z[WARM_UP + 1..hold], ridge);
            let p: Vec<f64> = (hold..end).map(|k| dot(&c, &states[k - 1])).collect();
            rmse(&z[hold..end], &p)
        };
        let ridge = [0.1, 0.3, 1.0, 3.0, 10.0, 30.0, 100.0].into_iter()
            .min_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap_or(1.0);
        let c = least_squares(&states[WARM_UP..end - 1], &z[WARM_UP + 1..end], ridge);
        (fit..z.len()).map(|k| centre + spread * dot(&c, &states[k - 1])).collect()
    };
    let observed = q[fit..].to_vec();
    let mut runs: Vec<(f64, Vec<f64>)> = (0..NETWORKS as u64).map(|s| {
        let p = run(s);
        (rmse(&observed, &p), p)
    }).collect();
    runs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let usual: Vec<f64> = (fit..q.len()).map(|k| {
        let same: Vec<f64> = (0..fit).filter(|j| j % 12 == k % 12).map(|j| q[j]).collect();
        mean(&same)
    }).collect();
    let middle = &runs[NETWORKS / 2];
    EchoStateResult {
        networks: runs.len() as f64, rmse: middle.0,
        rmse_last_month: rmse(&observed, &q[fit - 1..q.len() - 1]),
        rmse_season: rmse(&observed, &usual),
        best_network: runs[0].0, worst_network: runs[NETWORKS - 1].0,
        predicted: middle.1.clone(), observed,
    }
}

// ---------- 2. Neural network against the power equation ----------

#[derive(Clone, Debug)]
pub struct NeuralResult {
    pub error_network: f64, pub error_equation: f64, pub error_average: f64,
    pub fit_error_network: f64, pub efficiency: f64, pub months_below_seen: f64,
    pub observed: Vec<f64>, pub network: Vec<f64>, pub equation: Vec<f64>,
}
/// Hoover's generation from level and release: a small neural network, and the
/// power equation with one fitted number.
pub fn neural_ai() -> NeuralResult {
    const HIDDEN: usize = 6;
    const WEIGHTS: usize = 4 * HIDDEN + 1;
    let m = hoover();
    let (fit, test) = m.split_at(FIT_MONTHS);
    let col = |f: fn(&Month) -> f64| { let v: Vec<f64> = fit.iter().map(f).collect(); (mean(&v), sd(&v)) };
    let (l, q, g) = (col(|x| x.level), col(|x| x.release), col(|x| x.daily_gwh));
    let input = |x: &Month| [(x.level - l.0) / l.1, (x.release - q.0) / q.1];
    // w: per hidden unit two input weights, a bias and an output weight; then a bias.
    let hidden = |w: &[f64], i: [f64; 2], h: usize| (w[4 * h] * i[0] + w[4 * h + 1] * i[1] + w[4 * h + 2]).tanh();
    let eval = |w: &[f64], i: [f64; 2]| w[WEIGHTS - 1]
        + (0..HIDDEN).map(|h| w[4 * h + 3] * hidden(w, i, h)).sum::<f64>();
    let data: Vec<([f64; 2], f64)> = fit.iter().map(|x| (input(x), (x.daily_gwh - g.0) / g.1)).collect();
    let train = |seed: u64| {
        let mut r = Rng(seed * 104_729 + 5);
        let mut w: Vec<f64> = (0..WEIGHTS).map(|_| 0.5 * r.gauss()).collect();
        let (mut a, mut b) = (vec![0.0; WEIGHTS], vec![0.0; WEIGHTS]);
        for k in 1..=2500 { // Adam, all months at once
            let mut d: Vec<f64> = w.iter().map(|x| 1e-3 * x).collect();
            for (i, y) in &data {
                let e = 2.0 * (eval(&w, *i) - y) / data.len() as f64;
                for h in 0..HIDDEN {
                    let s = hidden(&w, *i, h);
                    let back = e * w[4 * h + 3] * (1.0 - s * s);
                    d[4 * h] += back * i[0];
                    d[4 * h + 1] += back * i[1];
                    d[4 * h + 2] += back;
                    d[4 * h + 3] += e * s;
                }
                d[WEIGHTS - 1] += e;
            }
            for j in 0..WEIGHTS {
                a[j] = 0.9 * a[j] + 0.1 * d[j];
                b[j] = 0.999 * b[j] + 0.001 * d[j] * d[j];
                let (ma, mb) = (a[j] / (1.0 - 0.9f64.powi(k)), b[j] / (1.0 - 0.999f64.powi(k)));
                w[j] -= 0.01 * ma / (mb.sqrt() + 1e-8);
            }
        }
        w
    };
    // Average of five networks with different starts.
    let nets: Vec<Vec<f64>> = (0..5).map(train).collect();
    let network = |x: &Month| (g.0 + g.1 * mean(&nets.iter().map(|w| eval(w, input(x))).collect::<Vec<_>>())) * x.days;
    let efficiency = fitted_efficiency(fit);
    let equation: Vec<f64> = test.iter().map(|x| efficiency * water_energy(x, HOOVER_TAILWATER_FT) * x.days).collect();
    let monthly = |v: &[Month]| -> Vec<f64> { v.iter().map(|x| x.daily_gwh * x.days).collect() };
    let predicted: Vec<f64> = test.iter().map(network).collect();
    let observed = monthly(test);
    let lowest = fit.iter().map(|x| x.level).fold(f64::MAX, f64::min);
    NeuralResult {
        error_network: percent_error(&observed, &predicted),
        error_equation: percent_error(&observed, &equation),
        error_average: percent_error(&observed, &test.iter().map(|x| g.0 * x.days).collect::<Vec<_>>()),
        fit_error_network: percent_error(&monthly(fit), &fit.iter().map(network).collect::<Vec<_>>()),
        months_below_seen: test.iter().filter(|x| x.level < lowest).count() as f64,
        efficiency, observed, network: predicted, equation,
    }
}

// ---------- 3. Dynamic mode decomposition ----------

type Complex = (f64, f64);
fn mul(a: Complex, b: Complex) -> Complex { (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0) }
fn div(a: Complex, b: Complex) -> Complex {
    let s = (b.0 * b.0 + b.1 * b.1).max(1e-300);
    ((a.0 * b.0 + a.1 * b.1) / s, (a.1 * b.0 - a.0 * b.1) / s)
}
/// Eigenvalues from the characteristic polynomial (Faddeev-LeVerrier, Durand-Kerner).
fn eigenvalues(a: &[Vec<f64>]) -> Vec<Complex> {
    let n = a.len();
    let times = |x: &[Vec<f64>], y: &[Vec<f64>]| -> Vec<Vec<f64>> {
        x.iter().map(|r| (0..n).map(|j| (0..n).map(|k| r[k] * y[k][j]).sum()).collect()).collect()
    };
    let mut c = vec![1.0]; // highest power first
    let mut m = vec![vec![0.0; n]; n];
    for k in 1..=n {
        for (i, row) in m.iter_mut().enumerate() { row[i] += c[k - 1]; }
        m = times(a, &m);
        c.push(-(0..n).map(|i| m[i][i]).sum::<f64>() / k as f64);
    }
    let mut z: Vec<Complex> = (0..n).map(|k| {
        let t = std::f64::consts::TAU * k as f64 / n as f64 + 0.4;
        (0.9 * t.cos(), 0.9 * t.sin())
    }).collect();
    for _ in 0..500 {
        for i in 0..n {
            let mut p = (0.0, 0.0);
            for v in &c { p = mul(p, z[i]); p.0 += v; }
            let d = (0..n).filter(|j| *j != i).fold((1.0, 0.0), |d, j| mul(d, (z[i].0 - z[j].0, z[i].1 - z[j].1)));
            let s = div(p, d);
            z[i] = (z[i].0 - s.0, z[i].1 - s.1);
        }
    }
    z
}

#[derive(Clone, Debug)]
pub struct DmdResult {
    pub modes: f64, pub period_months: f64, pub period_half_life: f64, pub slowest_half_life: f64,
    pub largest: f64, pub error_ft: Vec<f64>, pub error_same_ft: Vec<f64>,
}
/// Dynamic mode decomposition of Lake Mead (level, net inflow, release,
/// generation, with the month before): its modes, and level forecasts up to a
/// year ahead against "the level stays the same".
pub fn dmd() -> DmdResult {
    let (m, q) = (hoover(), mead_inflow());
    let raw = |t: usize| [m[t].level, q[t - 1], m[t].release, m[t].daily_gwh];
    let stats: Vec<(f64, f64)> = (0..4).map(|k| {
        let v: Vec<f64> = (1..FIT_MONTHS).map(|t| raw(t)[k]).collect();
        (mean(&v), sd(&v))
    }).collect();
    let state = |t: usize| -> Vec<f64> { [t, t - 1].iter().flat_map(|s|
        raw(*s).into_iter().zip(&stats).map(|(v, c)| (v - c.0) / c.1).collect::<Vec<_>>()).collect() };
    let x: Vec<Vec<f64>> = (2..FIT_MONTHS - 1).map(state).collect();
    let a: Vec<Vec<f64>> = (0..8).map(|k| {
        let y: Vec<f64> = (3..FIT_MONTHS).map(|t| state(t)[k]).collect();
        least_squares(&x, &y, 1e-3)
    }).collect();
    let values = eigenvalues(&a);
    let size = |z: &Complex| (z.0 * z.0 + z.1 * z.1).sqrt();
    let half_life = |s: f64| if s < 1.0 { 0.5f64.ln() / s.max(1e-9).ln() } else { f64::INFINITY };
    let wave = values.iter().filter(|z| z.1 > 1e-6).max_by(|p, q| size(p).total_cmp(&size(q)));
    let largest = values.iter().map(size).fold(0.0, f64::max);
    let (mut error, mut same) = (vec![0.0; 12], vec![0.0; 12]);
    for ahead in 1..=12 {
        let (mut p, mut s, mut o) = (vec![], vec![], vec![]);
        for t in FIT_MONTHS - 1..m.len() - ahead {
            let mut v = state(t);
            for _ in 0..ahead { v = a.iter().map(|r| dot(r, &v)).collect(); }
            p.push(stats[0].0 + stats[0].1 * v[0]);
            s.push(m[t].level);
            o.push(m[t + ahead].level);
        }
        error[ahead - 1] = rmse(&o, &p);
        same[ahead - 1] = rmse(&o, &s);
    }
    DmdResult {
        modes: values.len() as f64,
        period_months: wave.map_or(0.0, |z| std::f64::consts::TAU / z.1.atan2(z.0)),
        period_half_life: wave.map_or(0.0, |z| half_life(size(z)).min(9999.0)),
        slowest_half_life: half_life(largest).min(9999.0), largest,
        error_ft: error, error_same_ft: same,
    }
}

// ---------- 4. Gaussian process and Shapley shares ----------

#[derive(Clone, Debug)]
pub struct GpShapResult {
    pub error_process: f64, pub error_equation: f64, pub inside_band: f64,
    pub share_level: f64, pub share_release: f64, pub share_month: f64, pub sum_gap: f64,
    pub observed: Vec<f64>, pub predicted: Vec<f64>,
}
/// Gaussian process for Hoover's daily generation from level, release and
/// month; Shapley values split each prediction exactly between the three.
pub fn gp_shap() -> GpShapResult {
    let m = hoover();
    let (fit, test) = m.split_at(FIT_MONTHS);
    let level: Vec<f64> = fit.iter().map(|x| x.level).collect();
    let release: Vec<f64> = fit.iter().map(|x| x.release).collect();
    let y: Vec<f64> = fit.iter().map(|x| x.daily_gwh).collect();
    let (cl, cq, cy) = ((mean(&level), sd(&level)), (mean(&release), sd(&release)), (mean(&y), sd(&y)));
    // Features: level, release, month (as an angle).
    let point = |t: usize| [(m[t].level - cl.0) / cl.1, (m[t].release - cq.0) / cq.1,
        std::f64::consts::TAU * (t % 12) as f64 / 12.0];
    let kernel = |a: &[f64; 3], b: &[f64; 3], s: &[f64; 3]| {
        let turn = 2.0 * ((a[2] - b[2]) / 2.0).sin();
        (-0.5 * (((a[0] - b[0]) / s[0]).powi(2) + ((a[1] - b[1]) / s[1]).powi(2) + (turn / s[2]).powi(2))).exp()
    };
    let x: Vec<[f64; 3]> = (0..FIT_MONTHS).map(point).collect();
    let target: Vec<f64> = y.iter().map(|v| (v - cy.0) / cy.1).collect();
    // Signal variance 4: levels far from the fitting years stay possible.
    const SIGNAL: f64 = 4.0;
    let factor = |s: &[f64; 3], noise: f64| cholesky(&(0..x.len()).map(|i| (0..x.len()).map(|j|
        SIGNAL * kernel(&x[i], &x[j], s) + if i == j { noise * noise } else { 0.0 }).collect()).collect::<Vec<_>>());
    // Length scales and noise by the largest likelihood of the fitting months.
    let mut best = (f64::NEG_INFINITY, [1.0; 3], 0.1);
    for a in [1.0, 3.0, 9.0] { for b in [1.0, 3.0, 9.0] { for c in [1.0, 3.0, 9.0] {
        for noise in [0.05, 0.1, 0.2] {
            let l = factor(&[a, b, c], noise);
            let v = forward(&l, &target);
            let score = -0.5 * dot(&v, &v) - (0..l.len()).map(|i| l[i][i].ln()).sum::<f64>();
            if score > best.0 { best = (score, [a, b, c], noise); }
        }
    }}}
    let (_, scale, noise) = best;
    let l = factor(&scale, noise);
    let weights = backward(&l, &forward(&l, &target));
    let value = |p: &[f64; 3]| SIGNAL * x.iter().zip(&weights).map(|(q, w)| w * kernel(p, q, &scale)).sum::<f64>();
    let (mut predicted, mut inside) = (vec![], 0.0);
    let (mut shares, mut gap) = ([0.0; 3], 0.0f64);
    for (k, now) in test.iter().enumerate() {
        let p = point(FIT_MONTHS + k);
        let f = value(&p);
        let v = forward(&l, &x.iter().map(|q| SIGNAL * kernel(&p, q, &scale)).collect::<Vec<_>>());
        let spread = (SIGNAL + noise * noise - dot(&v, &v)).max(0.0).sqrt() * cy.1;
        let daily = cy.0 + cy.1 * f;
        if (daily - now.daily_gwh).abs() <= 1.645 * spread { inside += 1.0; }
        predicted.push(daily * now.days);
        // Mean prediction with some features fixed at this month's values and the
        // others taken from the fitting months.
        let mut part = [0.0; 8];
        for (set, out) in part.iter_mut().enumerate() {
            *out = mean(&x.iter().map(|b| value(&std::array::from_fn(|i| if set >> i & 1 == 1 { p[i] } else { b[i] })))
                .collect::<Vec<_>>());
        }
        let mut total = 0.0;
        for i in 0..3 {
            let (a, b) = ((i + 1) % 3, (i + 2) % 3);
            let gain = |set: usize| part[set | 1 << i] - part[set];
            let phi = gain(0) / 3.0 + (gain(1 << a) + gain(1 << b)) / 6.0 + gain(1 << a | 1 << b) / 3.0;
            shares[i] += phi.abs();
            total += phi;
        }
        gap = gap.max((total - (part[7] - part[0])).abs());
    }
    let sum: f64 = shares.iter().sum();
    let observed: Vec<f64> = test.iter().map(|x| x.daily_gwh * x.days).collect();
    let efficiency = fitted_efficiency(fit);
    let equation: Vec<f64> = test.iter().map(|x| efficiency * water_energy(x, HOOVER_TAILWATER_FT) * x.days).collect();
    GpShapResult {
        error_process: percent_error(&observed, &predicted), error_equation: percent_error(&observed, &equation),
        inside_band: inside / test.len() as f64,
        share_level: shares[0] / sum, share_release: shares[1] / sum, share_month: shares[2] / sum,
        sum_gap: gap, observed, predicted,
    }
}

// ---------- 5. Learning a cause graph ----------

fn correlation(a: &[f64], b: &[f64]) -> f64 {
    let (ma, mb) = (mean(a), mean(b));
    a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum::<f64>() / a.len() as f64 / (sd(a) * sd(b)).max(1e-300)
}
/// Correlation of a and b after removing what the others explain.
fn partial_correlation(v: &[Vec<f64>], a: usize, b: usize, given: &[usize]) -> f64 {
    if given.is_empty() { return correlation(&v[a], &v[b]); }
    let rest = |k: usize| -> Vec<f64> {
        let rows: Vec<Vec<f64>> = (0..v[k].len()).map(|t| given.iter().map(|g| v[*g][t]).chain([1.0]).collect()).collect();
        let c = least_squares(&rows, &v[k], 0.0);
        rows.iter().zip(&v[k]).map(|(r, y)| y - dot(r, &c)).collect()
    };
    correlation(&rest(a), &rest(b))
}
/// Pairs of the graph: level-release, level-generation, level-change,
/// release-generation, release-change, generation-change.
pub const CAUSE_PAIRS: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];

#[derive(Clone, Debug)]
pub struct CausalLearningResult {
    /// Real links found of 3, and false links of 2, per dam.
    pub found: [f64; 2], pub wrong: [f64; 2], pub months: [f64; 2],
    /// 1 = link kept, for the pairs in CAUSE_PAIRS; Hoover then Grand Coulee.
    pub links: [f64; 12],
}
/// PC algorithm on both dams: a link is dropped when the pair is unrelated once
/// other variables are known (1% level). Known from physics: level and release
/// drive generation, release changes the level; generation itself does not, and
/// the level does not change itself. Level-release is the operators' choice.
pub fn causal_learning() -> CausalLearningResult {
    let mut r = CausalLearningResult { found: [0.0; 2], wrong: [0.0; 2], months: [0.0; 2], links: [0.0; 12] };
    let mead: Vec<Option<Month>> = hoover().into_iter().map(Some).collect();
    for (dam, record) in [mead, coulee()].into_iter().enumerate() {
        let (mut rows, mut month) = (vec![vec![]; 4], vec![]);
        for t in 1..record.len() - 1 {
            let (Some(a), Some(b), Some(c)) = (record[t - 1], record[t], record[t + 1]) else { continue };
            // Mead's level is a monthly mean, Coulee's the last day of the month.
            let (level, change) = if dam == 0 { (b.level, (c.level - a.level) / 2.0) }
                else { ((a.level + b.level) / 2.0, b.level - a.level) };
            for (k, v) in [level, b.release, b.daily_gwh, change].into_iter().enumerate() { rows[k].push(v); }
            month.push(t % 12);
        }
        let v: Vec<Vec<f64>> = rows.iter().map(|x| without_season(x, &month)).collect();
        let n = month.len() as f64;
        let mut keep = [true; 6];
        for size in 0..=2 {
            for (k, (a, b)) in CAUSE_PAIRS.into_iter().enumerate() {
                let others: Vec<usize> = (0..4).filter(|o| *o != a && *o != b).collect();
                let sets: Vec<Vec<usize>> = match size {
                    0 => vec![vec![]],
                    1 => others.iter().map(|o| vec![*o]).collect(),
                    _ => vec![others],
                };
                for s in sets {
                    // Eleven monthly averages were taken off as well.
                    let z = partial_correlation(&v, a, b, &s).clamp(-0.999_999, 0.999_999).atanh()
                        * (n - 11.0 - s.len() as f64 - 3.0).sqrt();
                    if z.abs() < 2.576 { keep[k] = false; }
                }
            }
        }
        for k in 0..6 { r.links[dam * 6 + k] = if keep[k] { 1.0 } else { 0.0 }; }
        r.found[dam] = [1, 3, 4].iter().filter(|k| keep[**k]).count() as f64;
        r.wrong[dam] = [2, 5].iter().filter(|k| keep[**k]).count() as f64;
        r.months[dam] = n;
    }
    r
}

// ---------- 6. Mediation ----------

#[derive(Clone, Debug)]
pub struct MediationResult {
    pub total: f64, pub direct: [f64; 3], pub through_release: [f64; 3],
}
/// How the lake level acts on Hoover's generation: directly, through the head,
/// and through the release that goes with it. Percent of generation per percent
/// of head; each with a 90% range from resampling whole years.
pub fn mediation() -> MediationResult {
    let m = hoover();
    let month: Vec<usize> = (0..m.len()).map(|t| t % 12).collect();
    let column = |f: &dyn Fn(&Month) -> f64| without_season(&m.iter().map(f).collect::<Vec<_>>(), &month);
    let head = column(&|x| (x.level - HOOVER_TAILWATER_FT).ln());
    let release = column(&|x| x.release.ln());
    let energy = column(&|x| x.daily_gwh.ln());
    let effects = |pick: &[usize]| {
        let one: Vec<Vec<f64>> = pick.iter().map(|t| vec![head[*t], 1.0]).collect();
        let two: Vec<Vec<f64>> = pick.iter().map(|t| vec![head[*t], release[*t], 1.0]).collect();
        let y: Vec<f64> = pick.iter().map(|t| energy[*t]).collect();
        let q: Vec<f64> = pick.iter().map(|t| release[*t]).collect();
        let (a, b) = (least_squares(&one, &q, 0.0)[0], least_squares(&two, &y, 0.0));
        (b[0], a * b[1])
    };
    let whole = effects(&(0..m.len()).collect::<Vec<_>>());
    let mut rng = Rng(2024);
    let mut draws: [Vec<f64>; 2] = Default::default();
    for _ in 0..1000 {
        let pick: Vec<usize> = (0..10).flat_map(|_| { let y = rng.below(10); y * 12..y * 12 + 12 }).collect();
        let e = effects(&pick);
        draws[0].push(e.0);
        draws[1].push(e.1);
    }
    let range = |v: f64, d: &[f64]| [v, quantile(d, 0.05), quantile(d, 0.95)];
    MediationResult {
        total: whole.0 + whole.1,
        direct: range(whole.0, &draws[0]), through_release: range(whole.1, &draws[1]),
    }
}

// ---------- 7. Bayesian optimisation ----------

#[derive(Clone, Debug)]
pub struct BayesOptResult {
    pub trials: f64, pub best_error: f64, pub error_guided: f64, pub error_random: f64,
    pub wins: f64, pub efficiency: f64, pub tailwater_ft: f64,
    pub guided: Vec<f64>, pub random: Vec<f64>,
}
/// Find Hoover's efficiency and tailwater level in 25 trials, guided by a
/// Gaussian process or at random. The exact answer is known: least squares.
pub fn bayes_opt() -> BayesOptResult {
    const TRIALS: usize = 25;
    const REPEATS: usize = 20;
    let m = hoover();
    let fit = &m[..FIT_MONTHS];
    let observed: Vec<f64> = fit.iter().map(|x| x.daily_gwh * x.days).collect();
    let error = |efficiency: f64, tailwater: f64| rmse(&observed,
        &fit.iter().map(|x| efficiency * water_energy(x, tailwater) * x.days).collect::<Vec<_>>());
    // energy = efficiency * (a - tailwater * b) is linear in two numbers.
    let rows: Vec<Vec<f64>> = fit.iter().map(|x| {
        let b = water_energy(x, x.level - 1.0) * x.days;
        vec![b * x.level, b]
    }).collect();
    let c = least_squares(&rows, &observed, 0.0);
    let (efficiency, tailwater) = (c[0], -c[1] / c[0]);
    let best = error(efficiency, tailwater);
    // Search box: efficiency 0.5-1.1, tailwater 400-800 ft.
    let f = |p: &[f64; 2]| error(0.5 + 0.6 * p[0], 400.0 + 400.0 * p[1]);
    let near = |a: &[f64; 2], b: &[f64; 2]| (-((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)) / (2.0 * 0.25 * 0.25)).exp();
    let (mut guided, mut random) = (vec![0.0; TRIALS], vec![0.0; TRIALS]);
    let mut wins = 0.0;
    for repeat in 0..REPEATS as u64 {
        let mut r = Rng(repeat * 6151 + 3);
        let mut lowest = [f64::MAX; 2];
        let mut tried: Vec<([f64; 2], f64)> = vec![];
        for k in 0..TRIALS {
            let blind = [r.next(), r.next()];
            lowest[1] = lowest[1].min(f(&blind));
            random[k] += lowest[1] / REPEATS as f64;
            // Both start with the same five random trials.
            let next = if k < 5 { blind } else {
                let y: Vec<f64> = tried.iter().map(|t| t.1.ln()).collect();
                let (my, sy) = (mean(&y), sd(&y).max(1e-9));
                let l = cholesky(&tried.iter().enumerate().map(|(i, a)| tried.iter().enumerate().map(|(j, b)|
                    near(&a.0, &b.0) + if i == j { 1e-6 } else { 0.0 }).collect()).collect::<Vec<_>>());
                let w = backward(&l, &forward(&l, &y.iter().map(|v| (v - my) / sy).collect::<Vec<_>>()));
                let goal = (y.iter().cloned().fold(f64::MAX, f64::min) - my) / sy;
                let incumbent = tried.iter().min_by(|a, b| a.1.total_cmp(&b.1)).map_or(blind, |t| t.0);
                let gain = |p: &[f64; 2]| {
                    let k: Vec<f64> = tried.iter().map(|t| near(p, &t.0)).collect();
                    let v = forward(&l, &k);
                    let s = (1.0 - dot(&v, &v)).max(1e-12).sqrt();
                    let u = (goal - dot(&k, &w)) / s;
                    s * (u * normal_cdf(u) + (-0.5 * u * u).exp() / (std::f64::consts::TAU).sqrt())
                };
                (0..400).map(|j| if j % 2 == 0 { [r.next(), r.next()] } else {
                    let near = if j % 4 == 1 { 0.1 } else { 0.02 };
                    std::array::from_fn(|i| (incumbent[i] + near * r.gauss()).clamp(0.0, 1.0))
                }).map(|p| (gain(&p), p)).max_by(|a, b| a.0.total_cmp(&b.0)).map_or(blind, |g| g.1)
            };
            let value = f(&next);
            tried.push((next, value));
            lowest[0] = lowest[0].min(value);
            guided[k] += lowest[0] / REPEATS as f64;
        }
        if lowest[0] < lowest[1] { wins += 1.0; }
    }
    BayesOptResult {
        trials: guided.len() as f64, best_error: best,
        error_guided: guided[TRIALS - 1], error_random: random[TRIALS - 1],
        wins: wins / REPEATS as f64, efficiency, tailwater_ft: tailwater, guided, random,
    }
}
/// Normal distribution function (Abramowitz and Stegun 26.2.17).
fn normal_cdf(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.231_641_9 * x.abs());
    let tail = (-0.5 * x * x).exp() / (std::f64::consts::TAU).sqrt() * t * (0.319_381_530
        + t * (-0.356_563_782 + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
    if x >= 0.0 { 1.0 - tail } else { tail }
}

// ---------- 8. CMA-ES and differential evolution ----------

/// Eigenvalues and vectors (columns) of a symmetric matrix, Jacobi rotations.
fn symmetric_eigen(mut a: [[f64; 4]; 4]) -> ([f64; 4], [[f64; 4]; 4]) {
    let mut v: [[f64; 4]; 4] = std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }));
    for _ in 0..30 {
        for p in 0..3 { for q in p + 1..4 {
            if a[p][q].abs() < 1e-300 { continue; }
            let angle = 0.5 * (2.0 * a[p][q]).atan2(a[q][q] - a[p][p]);
            let (s, c) = angle.sin_cos();
            for k in 0..4 { let (x, y) = (a[k][p], a[k][q]); a[k][p] = c * x - s * y; a[k][q] = s * x + c * y; }
            for k in 0..4 { let (x, y) = (a[p][k], a[q][k]); a[p][k] = c * x - s * y; a[q][k] = s * x + c * y; }
            for row in v.iter_mut() { let (x, y) = (row[p], row[q]); row[p] = c * x - s * y; row[q] = s * x + c * y; }
        }}
    }
    (std::array::from_fn(|i| a[i][i].max(1e-300)), v)
}
type Point = [f64; 4];
/// Standard CMA-ES (Hansen's defaults) from the middle of the unit box.
fn cma_es(f: &dyn Fn(&Point) -> f64, budget: usize, seed: u64) -> (f64, Point) {
    const N: f64 = 4.0;
    let (lambda, mu) = (8usize, 4usize);
    let raw: Vec<f64> = (0..mu).map(|i| (4.5f64).ln() - ((i + 1) as f64).ln()).collect();
    let w: Vec<f64> = raw.iter().map(|x| x / raw.iter().sum::<f64>()).collect();
    let mu_eff = 1.0 / dot(&w, &w);
    let cc = (4.0 + mu_eff / N) / (N + 4.0 + 2.0 * mu_eff / N);
    let cs = (mu_eff + 2.0) / (N + mu_eff + 5.0);
    let c1 = 2.0 / ((N + 1.3).powi(2) + mu_eff);
    let cmu = (1.0 - c1).min(2.0 * (mu_eff - 2.0 + 1.0 / mu_eff) / ((N + 2.0).powi(2) + mu_eff));
    let damp = 1.0 + 2.0 * (((mu_eff - 1.0) / (N + 1.0)).sqrt() - 1.0).max(0.0) + cs;
    let chi = N.sqrt() * (1.0 - 1.0 / (4.0 * N) + 1.0 / (21.0 * N * N));
    let mut r = Rng(seed);
    let mut centre: Point = std::array::from_fn(|_| 0.2 + 0.6 * r.next());
    let mut sigma = 0.3;
    let (mut pc, mut ps) = ([0.0; 4], [0.0; 4]);
    let mut c: [[f64; 4]; 4] = std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }));
    let mut best = (f64::MAX, centre);
    for g in 1..=budget / lambda {
        let (d, b) = symmetric_eigen(c);
        let mut all: Vec<(f64, Point)> = (0..lambda).map(|_| {
            let z: Point = std::array::from_fn(|i| d[i].sqrt() * r.gauss());
            let y: Point = std::array::from_fn(|i| dot(&b[i], &z));
            (f(&std::array::from_fn(|i| centre[i] + sigma * y[i])), y)
        }).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        if all[0].0 < best.0 { best = (all[0].0, std::array::from_fn(|i| centre[i] + sigma * all[0].1[i])); }
        let y: Point = std::array::from_fn(|i| (0..mu).map(|k| w[k] * all[k].1[i]).sum());
        for i in 0..4 { centre[i] += sigma * y[i]; }
        // C^-1/2 y
        let turned: Point = std::array::from_fn(|j| (0..4).map(|i| b[i][j] * y[i]).sum::<f64>() / d[j].sqrt());
        for i in 0..4 { ps[i] = (1.0 - cs) * ps[i] + (cs * (2.0 - cs) * mu_eff).sqrt() * dot(&b[i], &turned); }
        let length = dot(&ps, &ps).sqrt();
        let h = if length / (1.0 - (1.0 - cs).powi(2 * g as i32)).sqrt() / chi < 1.4 + 2.0 / (N + 1.0) { 1.0 } else { 0.0 };
        for i in 0..4 { pc[i] = (1.0 - cc) * pc[i] + h * (cc * (2.0 - cc) * mu_eff).sqrt() * y[i]; }
        for i in 0..4 { for j in 0..4 {
            c[i][j] = (1.0 - c1 - cmu) * c[i][j] + c1 * (pc[i] * pc[j] + (1.0 - h) * cc * (2.0 - cc) * c[i][j])
                + cmu * (0..mu).map(|k| w[k] * all[k].1[i] * all[k].1[j]).sum::<f64>();
        }}
        sigma = (sigma * ((cs / damp) * (length / chi - 1.0)).exp()).clamp(1e-14, 1.0);
    }
    best
}
/// Differential evolution, rand/1/bin with F = 0.7 and CR = 0.9.
fn differential_evolution(f: &dyn Fn(&Point) -> f64, budget: usize, seed: u64) -> (f64, Point) {
    const MEMBERS: usize = 20;
    let mut r = Rng(seed);
    let mut group: Vec<(f64, Point)> = (0..MEMBERS).map(|_| {
        let p = std::array::from_fn(|_| r.next());
        (f(&p), p)
    }).collect();
    for k in 0..budget - MEMBERS {
        let i = k % MEMBERS;
        let mut other = || loop { let j = r.below(MEMBERS); if j != i { return group[j].1; } };
        let (a, b, c) = (other(), other(), other());
        let keep = r.below(4);
        let p: Point = std::array::from_fn(|j| if j == keep || r.next() < 0.9 { a[j] + 0.7 * (b[j] - c[j]) } else { group[i].1[j] });
        let v = f(&p);
        if v <= group[i].0 { group[i] = (v, p); }
    }
    group.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((f64::MAX, [0.5; 4]))
}

#[derive(Clone, Debug)]
pub struct OptimiserResult {
    pub error_cma: f64, pub error_de: f64, pub gap_cma: f64, pub gap_de: f64,
    pub test_error_four: f64, pub test_error_one: f64, pub fit_error_one: f64,
    pub efficiency: f64, pub drift: f64, pub flow_power: f64, pub head_power: f64,
}
/// Two optimisers calibrate the same four numbers of the power equation
/// (efficiency, its yearly drift, powers of flow and head); the held-out years show
/// whether the extra numbers were worth it.
pub fn cmaes_diffev() -> OptimiserResult {
    const EVALUATIONS: usize = 800;
    const RUNS: usize = 11;
    let m = hoover();
    let (fit, test) = m.split_at(FIT_MONTHS);
    let observed = |v: &[Month]| -> Vec<f64> { v.iter().map(|x| x.daily_gwh).collect() };
    let flow = mean(&fit.iter().map(|x| x.release).collect::<Vec<_>>());
    let head = mean(&fit.iter().map(|x| x.level - HOOVER_TAILWATER_FT).collect::<Vec<_>>());
    // Unit box to numbers: efficiency 0.6-1.1, drift -5 to +5% a year from
    // mid-2018, powers 0.5-1.5.
    let numbers = |p: &Point| [0.6 + 0.5 * p[0], -0.05 + 0.1 * p[1], 0.5 + p[2], 0.5 + p[3]];
    let predict = |p: &Point, v: &[Month], first: usize| -> Vec<f64> {
        let [e, d, a, b] = numbers(p);
        v.iter().enumerate().map(|(t, x)| e * (1.0 + d * ((first + t) as f64 / 12.0 - 3.5)) * 9.81 * flow * (x.release / flow).powf(a) * head * 0.3048
            * ((x.level - HOOVER_TAILWATER_FT) / head).powf(b) * 24.0 / 1e6).collect()
    };
    let truth = observed(fit);
    // Outside the box the error grows, so the answer stays inside.
    let f = |p: &Point| {
        let out: f64 = p.iter().map(|x| (x - x.clamp(0.0, 1.0)).powi(2)).sum();
        percent_rmse(&truth, &predict(&p.map(|x| x.clamp(0.0, 1.0)), fit, 0)) + 100.0 * out
    };
    let middle = |method: fn(&dyn Fn(&Point) -> f64, usize, u64) -> (f64, Point)| {
        let mut all: Vec<_> = (0..RUNS as u64).map(|s| method(&f, EVALUATIONS, s * 31 + 1)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all[RUNS / 2]
    };
    let (a, b) = (middle(cma_es), middle(differential_evolution));
    // Reference: a much longer search.
    let exact = cma_es(&f, 20 * EVALUATIONS, 99);
    let exact = if exact.0 <= a.0.min(b.0) { exact } else if a.0 < b.0 { a } else { b };
    let one = fitted_efficiency(fit);
    let simple = |v: &[Month]| -> Vec<f64> { v.iter().map(|x| one * water_energy(x, HOOVER_TAILWATER_FT)).collect() };
    let [efficiency, drift, flow_power, head_power] = numbers(&exact.1.map(|x| x.clamp(0.0, 1.0)));
    OptimiserResult {
        error_cma: a.0, error_de: b.0, gap_cma: a.0 - exact.0, gap_de: b.0 - exact.0,
        test_error_four: percent_rmse(&observed(test), &predict(&exact.1.map(|x| x.clamp(0.0, 1.0)), test, FIT_MONTHS)),
        test_error_one: percent_rmse(&observed(test), &simple(test)),
        fit_error_one: percent_rmse(&truth, &simple(fit)),
        efficiency, drift, flow_power, head_power,
    }
}
/// Root mean square error in percent of the observed value.
fn percent_rmse(observed: &[f64], predicted: &[f64]) -> f64 {
    100.0 * (observed.iter().zip(predicted).map(|(o, p)| ((p - o) / o).powi(2)).sum::<f64>()
        / observed.len() as f64).sqrt()
}

// ---------- 9. Reinforcement learning ----------

/// October-March price minus April-September price over the year's mean, German
/// day-ahead market 2019-2024 (data/german-hourly-price-statistics-2019-2026.csv).
pub const WINTER_MINUS_SUMMER: [f64; 6] =
    [0.0558, 0.1557, 0.3735, -0.3954, 0.077, 0.1688];

#[derive(Clone, Debug)]
pub struct RlResult {
    pub gain_learned: f64, pub gain_even: f64, pub gain_perfect: f64,
    pub gain_learned_by_year: [f64; 3], pub winter_learned: f64, pub winter_recorded: f64,
    pub learned: Vec<f64>, pub recorded: Vec<f64>,
}
/// Q-learning decides how to spread each year's release from Lake Mead over the
/// months so that the energy earns most. Trained on 2015-2021 water with the
/// 2019-2021 price season; tested on 2022-2024 with those years' prices.
/// The yearly volume is the recorded one and every month stays between the
/// lowest and highest monthly release of the training years.
pub fn rl_release() -> RlResult {
    const BINS: usize = 25;
    const ACTIONS: usize = 7;
    let m = hoover();
    let volume = |x: &Month| x.release * x.days; // m3/s-days
    let seen: Vec<f64> = m[..FIT_MONTHS].iter().map(volume).collect();
    let low = seen.iter().cloned().fold(f64::MAX, f64::min);
    let high = seen.iter().cloned().fold(0.0, f64::max);
    let usual = mean(&WINTER_MINUS_SUMMER[..3]);
    let price = |month: usize, gap: f64| 1.0 + if (3..9).contains(&month) { -0.5 } else { 0.5 } * gap;
    let year = |y: usize| &m[y * 12..y * 12 + 12];
    let total = |y: usize| year(y).iter().map(volume).sum::<f64>();
    let earn = |x: &Month, v: f64, month: usize, gap: f64| price(month, gap) * v * (x.level - HOOVER_TAILWATER_FT);
    // Limits that keep the rest of the year possible.
    let limits = |left: f64, month: usize| {
        let after = (11 - month) as f64;
        let a = low.max(left - after * high);
        (a, high.min(left - after * low).max(a))
    };
    let bin = |left: f64, month: usize| {
        let after = (12 - month) as f64;
        (((left - after * low) / (after * (high - low))).clamp(0.0, 1.0) * (BINS - 1) as f64).round() as usize
    };
    let mut table = vec![[[0.0f64; ACTIONS]; BINS]; 12];
    let best = |row: &[f64; ACTIONS]| (0..ACTIONS).max_by(|a, b| row[*a].total_cmp(&row[*b])).unwrap_or(0);
    let release = |action: usize, left: f64, month: usize| {
        let (a, b) = limits(left, month);
        a + (b - a) * action as f64 / (ACTIONS - 1) as f64
    };
    let mut r = Rng(11);
    const EPISODES: usize = 30_000;
    for episode in 0..EPISODES {
        let y = r.below(FIT_MONTHS / 12);
        let explore = 1.0 - 0.95 * episode as f64 / EPISODES as f64;
        let rate = 0.2 * (1.0 - 0.9 * episode as f64 / EPISODES as f64);
        // A random start volume, so that all states are visited.
        let mut left = total(y) * (0.85 + 0.3 * r.next());
        left = left.clamp(12.0 * low, 12.0 * high);
        let scale = 1.0 / (high * 550.0);
        for month in 0..12 {
            let s = bin(left, month);
            let a = if r.next() < explore { r.below(ACTIONS) } else { best(&table[month][s]) };
            let v = release(a, left, month);
            let reward = scale * earn(&year(y)[month], v, month, usual);
            left -= v;
            let future = if month == 11 { 0.0 } else {
                let row = &table[month + 1][bin(left, month + 1)];
                row[best(row)]
            };
            table[month][s][a] += rate * (reward + future - table[month][s][a]);
        }
    }
    let (mut money, mut by_year) = ([0.0; 4], [0.0; 3]);
    let (mut learned, mut recorded) = (vec![], vec![]);
    for (k, y) in (FIT_MONTHS / 12..10).enumerate() {
        let gap = WINTER_MINUS_SUMMER[k + 3];
        // Hindsight: knows the year's prices and fills the dearest months first.
        let mut plan = [low; 12];
        let mut spare = total(y) - 12.0 * low;
        let mut order: Vec<usize> = (0..12).collect();
        let worth = |i: usize| earn(&year(y)[i], 1.0, i, gap);
        order.sort_by(|a, b| worth(*b).total_cmp(&worth(*a)));
        for i in order { let add = spare.min(high - low).max(0.0); plan[i] += add; spare -= add; }
        let mut left = total(y);
        let mut sums = [0.0; 4];
        for (i, x) in year(y).iter().enumerate() {
            let v = release(best(&table[i][bin(left, i)]), left, i);
            left -= v;
            for (sum, amount) in sums.iter_mut().zip([volume(x), v, total(y) / 12.0, plan[i]]) {
                *sum += earn(x, amount, i, gap);
            }
            learned.push(v / x.days);
            recorded.push(x.release);
        }
        for i in 0..4 { money[i] += sums[i]; }
        by_year[k] = 100.0 * (sums[1] / sums[0] - 1.0);
    }
    let gain = |i: usize| 100.0 * (money[i] / money[0] - 1.0);
    let winter = |v: &[f64]| {
        let part = |f: &dyn Fn(usize) -> bool| (0..v.len()).filter(|t| f(t % 12)).map(|t| v[t] * days(FIT_MONTHS + t)).sum::<f64>();
        part(&|i| !(3..9).contains(&i)) / part(&|_| true)
    };
    RlResult {
        gain_learned: gain(1), gain_even: gain(2), gain_perfect: gain(3), gain_learned_by_year: by_year,
        winter_learned: winter(&learned), winter_recorded: winter(&recorded), learned, recorded,
    }
}

// ---------- 10. Safe operating range ----------

/// Lake Mead: level (ft) and live storage (million acre-feet). Reclamation,
/// Lake Mead Reservoir Capacity Allocation, 2022: dead pool, lowest level for the
/// turbines, the same before 2016, top of joint use, highest water.
pub const MEAD_CAPACITY: [[f64; 2]; 5] =
    [[895.0, 0.0], [950.0, 2.006], [1050.0, 7.683], [1219.64, 26.12], [1229.0, 27.62]];

/// Level for a storage, a power curve between the published points.
fn mead_level(storage: f64) -> f64 {
    let k = (2..4).find(|k| storage <= MEAD_CAPACITY[*k][1]).unwrap_or(4);
    let ([z0, s0], [z1, s1]) = (MEAD_CAPACITY[k - 1], MEAD_CAPACITY[k]);
    let power = (s1 / s0).ln() / ((z1 - 895.0) / (z0 - 895.0)).ln();
    895.0 + (z0 - 895.0) * (storage.max(0.0) / s0).powf(1.0 / power)
}

#[derive(Clone, Debug)]
pub struct ViabilityResult {
    /// Lowest safe January level (ft) for release cuts of 0, 2, ... 20%; 0 = none.
    pub lowest_level: Vec<f64>,
    pub cut_needed: f64, pub level_now: f64, pub yearly_loss: f64,
    pub years_left_recorded: f64, pub years_left_dry: f64, pub dry_cut_needed: f64,
    pub curve_gap: f64,
}
/// Levels from which Lake Mead can stay between 950 ft (lowest for the turbines)
/// and 1,219.64 ft for ever if 2015-2024 repeats, for different release cuts.
pub fn viability() -> ViabilityResult {
    let (m, q) = (hoover(), mead_inflow());
    let maf = |rate: f64, d: f64| rate * d * 86_400.0 / M3_PER_ACRE_FOOT / 1e6;
    // The balance runs from mid-month to mid-month; month 0 takes the mean January.
    let january = mean(&(1..10).map(|y| q[12 * y - 1]).collect::<Vec<_>>());
    let water: Vec<(f64, f64)> = m.iter().enumerate().map(|(t, x)|
        (maf(if t == 0 { january } else { q[t - 1] }, x.days), maf(x.release, x.days))).collect();
    let (floor, roof) = (MEAD_CAPACITY[1][1], MEAD_CAPACITY[3][1]);
    // Lowest start that never falls below the floor. Water above the roof is spilled.
    let kernel = |years: std::ops::Range<usize>, cut: f64| -> Option<f64> {
        let steps: Vec<f64> = water[years.start * 12..years.end * 12].iter().map(|(i, o)| i - (1.0 - cut) * o).collect();
        // Safe start before each month, worked backwards until it stops changing.
        let mut need = floor;
        for _ in 0..200 {
            let mut now = need;
            for s in steps.iter().rev() {
                now = (now - s).max(floor);
                if now > roof { return None; }
            }
            if (now - need).abs() < 1e-9 { return Some(need); }
            need = now;
        }
        None
    };
    let needed = |years: std::ops::Range<usize>| {
        let part = &water[years.start * 12..years.end * 12];
        1.0 - part.iter().map(|w| w.0).sum::<f64>() / part.iter().map(|w| w.1).sum::<f64>()
    };
    let last = HOOVER_MONTHLY[HOOVER_MONTHLY.len() - 1].storage_af / 1e6;
    let years_left = |years: std::ops::Range<usize>| {
        let part = &water[years.start * 12..years.end * 12];
        let mut s = last;
        for t in 0..12_000 {
            let (i, o) = part[t % part.len()];
            s = (s + i - o).min(roof);
            if s < floor { return (t + 1) as f64 / 12.0; }
        }
        f64::INFINITY
    };
    // Three driest years in a row.
    let dry = (0..8).min_by(|a, b| {
        let sum = |y: usize| water[y * 12..y * 12 + 36].iter().map(|w| w.0).sum::<f64>();
        sum(*a).total_cmp(&sum(*b))
    }).unwrap_or(0);
    ViabilityResult {
        lowest_level: (0..=10).map(|k| kernel(0..10, k as f64 * 0.02).map_or(0.0, mead_level)).collect(),
        cut_needed: 100.0 * needed(0..10),
        level_now: m[m.len() - 1].level,
        yearly_loss: water.iter().map(|w| w.1 - w.0).sum::<f64>() / 10.0,
        years_left_recorded: years_left(0..10).min(999.0),
        years_left_dry: years_left(dry..dry + 3).min(999.0),
        dry_cut_needed: 100.0 * needed(dry..dry + 3),
        curve_gap: HOOVER_MONTHLY.iter().map(|x| (mead_level(x.storage_af / 1e6) - x.elevation_ft).abs()).fold(0.0, f64::max),
    }
}

// ---------- 11. Rule checking ----------

/// Lake Mead level below which a shortage is declared (2007 Interim Guidelines), ft.
const SHORTAGE_FT: f64 = 1075.0;
/// Installed power of Hoover and Grand Coulee, MW.
const HOOVER_MW: f64 = 2079.0;
const COULEE_MW: f64 = 6809.0;

/// One rule: months it broke, first such month (0 = January 2015, -1 = never) and
/// the closest it came, or the furthest it broke, in the rule's own unit.
#[derive(Clone, Copy, Debug)]
pub struct RuleCheck { pub broken: f64, pub first: f64, pub margin: f64 }

#[derive(Clone, Debug)]
pub struct TemporalLogicResult { pub rules: Vec<RuleCheck>, pub kept: f64 }
/// Rules over time (signal temporal logic) checked against the monthly records.
pub fn temporal_logic() -> TemporalLogicResult {
    let mead = hoover();
    let hoover: Vec<Option<Month>> = mead.iter().cloned().map(Some).collect();
    let coulee = coulee();
    let check = |v: Vec<(usize, f64)>| RuleCheck {
        broken: v.iter().filter(|x| x.1 < 0.0).count() as f64,
        first: v.iter().find(|x| x.1 < 0.0).map_or(-1.0, |x| x.0 as f64),
        margin: v.iter().map(|x| x.1).fold(f64::MAX, f64::min),
    };
    let always_above = |ft: f64| check(mead.iter().enumerate().map(|(t, m)| (t, m.level - ft)).collect());
    // Below the shortage line at t: some month within the next 24 is above it.
    let recovers = check((0..mead.len() - 24).filter(|t| mead[*t].level < SHORTAGE_FT).map(|t|
        (t, mead[t..t + 25].iter().map(|m| m.level - SHORTAGE_FT).fold(f64::MIN, f64::max))).collect());
    // Release up by more than a tenth: generation goes up too (percent change).
    let follows = |r: &[Option<Month>]| check((1..r.len()).filter_map(|t| {
        let (a, b) = (r[t - 1]?, r[t]?);
        (b.release > 1.1 * a.release).then_some((t, 100.0 * (b.daily_gwh / a.daily_gwh - 1.0)))
    }).collect());
    // Generation never above the energy in the water, or the installed power (percent).
    let physical = |r: &[Option<Month>], tail: f64| check(r.iter().enumerate().filter_map(|(t, m)|
        m.map(|m| (t, 100.0 * (1.0 - m.daily_gwh / water_energy(&m, tail))))).collect());
    let within = |r: &[Option<Month>], mw: f64| check(r.iter().enumerate().filter_map(|(t, m)|
        m.map(|m| (t, 100.0 * (1.0 - m.daily_gwh * 1000.0 / 24.0 / mw)))).collect());
    let rules = vec![
        always_above(SHORTAGE_FT), always_above(MEAD_CAPACITY[2][0]), always_above(MEAD_CAPACITY[1][0]), recovers,
        follows(&hoover), follows(&coulee),
        physical(&hoover, HOOVER_TAILWATER_FT), physical(&coulee, COULEE_TAILWATER_FT),
        within(&hoover, HOOVER_MW), within(&coulee, COULEE_MW),
    ];
    TemporalLogicResult { kept: rules.iter().filter(|r| r.broken == 0.0).count() as f64, rules }
}

// ---------- 12. Feedback loops ----------

#[derive(Clone, Debug)]
pub struct CausalLoopResult {
    pub variables: f64, pub links: f64, pub reinforcing: f64, pub balancing: f64,
    /// Strongest loop: its gain, then the variables along it (-1 = end).
    pub strongest_gain: f64, pub strongest: [f64; 6],
    /// Share of a small change in your lake's storage that is left after a month.
    pub plant_left: f64,
    /// Mead: storage change (million acre-feet a year) per 10 ft of level, and its t value.
    pub mead_slope: f64, pub mead_t: f64,
}
/// Every closed path through the links of the coupled model, found by search. A
/// loop's gain is the product of its links over the product of the variables'
/// own fading rates: 1 or more would run away.
pub fn causal_loop(p: &Params) -> CausalLoopResult {
    let a = crate::coupled_matrix();
    let n = a.len();
    let link = |to: usize, from: usize| to != from && a[to][from] != 0.0;
    let links = (0..n * n).filter(|k| link(k / n, k % n)).count();
    let (mut plus, mut minus, mut best) = (0.0, 0.0, (0.0f64, vec![]));
    // Each loop is counted once, from its lowest variable.
    let mut stack: Vec<(Vec<usize>, f64)> = (0..n).map(|i| (vec![i], 1.0)).collect();
    while let Some((path, gain)) = stack.pop() {
        let at = path[path.len() - 1];
        for next in path[0]..n {
            if !link(next, at) { continue; }
            let through = gain * a[next][at] / -a[next][next];
            if next == path[0] {
                if through > 0.0 { plus += 1.0 } else { minus += 1.0 }
                if through.abs() > best.0.abs() { best = (through, path.clone()); }
            } else if !path.contains(&next) {
                let mut longer = path.clone();
                longer.push(next);
                stack.push((longer, through));
            }
        }
    }
    let mut strongest = [-1.0; 6];
    for (o, k) in strongest.iter_mut().zip(&best.1) { *o = *k as f64; }
    // Your plant: two lakes 2% apart in storage, one month later.
    let after = |share: f64| {
        let mut s = State { volume_mm3: share * p.storage_max_mm3, ..State::default() };
        step(p, &mut s, 30.0);
        s.volume_mm3 / p.storage_max_mm3
    };
    let middle = 0.77;
    let plant_left = (after(middle + 0.01) - after(middle - 0.01)) / 0.02;
    // The same question to Lake Mead: does a high lake lose more water?
    let m = hoover();
    let level: Vec<f64> = m[..m.len() - 1].iter().map(|x| x.level / 10.0).collect();
    let change: Vec<f64> = (1..m.len()).map(|t|
        (HOOVER_MONTHLY[t].storage_af - HOOVER_MONTHLY[t - 1].storage_af) * 12.0 / 1e6).collect();
    let month: Vec<usize> = (0..level.len()).map(|t| (t + 1) % 12).collect();
    let (x, y) = (without_season(&level, &month), without_season(&change, &month));
    let slope = dot(&x, &y) / dot(&x, &x);
    let left: f64 = x.iter().zip(&y).map(|(a, b)| (b - slope * a).powi(2)).sum();
    let error = (left / (x.len() as f64 - 13.0) / dot(&x, &x)).sqrt();
    CausalLoopResult {
        variables: n as f64, links: links as f64, reinforcing: plus, balancing: minus,
        strongest_gain: best.0, strongest, plant_left, mead_slope: slope, mead_t: slope / error,
    }
}

// ---------- 13. Parts list ----------

#[derive(Clone, Debug)]
pub struct PartsResult {
    pub packages: f64, pub from_outside: f64, pub with_checksum: f64, pub in_page: f64, pub in_page_outside: f64,
}
/// Reads the lock file the program was built from.
pub fn parts_list() -> PartsResult {
    const LOCK: &str = include_str!("../../../Cargo.lock");
    let field = |b: &str, key: &str| b.lines().find_map(|l| l.strip_prefix(key))
        .map(|v| v.trim_matches(|c: char| " =\"".contains(c)).to_string());
    let blocks: Vec<&str> = LOCK.split("[[package]]").skip(1).collect();
    let needs = |b: &str| -> Vec<String> {
        b.split_once("dependencies = [").map_or(vec![], |(_, rest)| rest.split(']').next().unwrap_or("")
            .split(',').map(|d| d.trim().trim_matches('"').split(' ').next().unwrap_or("").to_string())
            .filter(|d| !d.is_empty()).collect())
    };
    // The page holds dam-core and whatever it needs.
    let mut page = vec!["dam-core".to_string()];
    let mut k = 0;
    while k < page.len() {
        let name = page[k].clone();
        for b in blocks.iter().filter(|b| field(b, "name").as_ref() == Some(&name)) {
            for d in needs(b) { if !page.contains(&d) { page.push(d); } }
        }
        k += 1;
    }
    let outside = |b: &&&str| field(b, "source").is_some();
    PartsResult {
        packages: blocks.len() as f64,
        from_outside: blocks.iter().filter(outside).count() as f64,
        with_checksum: blocks.iter().filter(|b| field(b, "checksum").is_some()).count() as f64,
        in_page: page.len() as f64,
        in_page_outside: blocks.iter().filter(outside)
            .filter(|b| field(b, "name").is_some_and(|n| page.contains(&n))).count() as f64,
    }
}
