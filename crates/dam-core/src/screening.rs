//! Shared calculations behind the 3D-wall labs. Every figure here is solved
//! from the current plant, or states the fixed engineering value it uses.

use crate::integration::runner;
use crate::wall3d::{wall3d, Wall3dParams, Wall3dResult};
use crate::{make_env, power_mw, run_mpc, Params};

/// Crest movement treated as the operating limit in the review and MPC labs.
pub const CROWN_LIMIT_MM: f64 = 150.0;
/// Hydraulic diffusivity of mass concrete for pore pressure, m2/s.
pub const PORE_DIFFUSIVITY: f64 = 2.0e-7;
const YEAR_S: f64 = 365.0 * 86400.0;

pub fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}

/// Standard normal cumulative probability (Abramowitz & Stegun 7.1.26).
pub fn normal_cdf(z: f64) -> f64 {
    let x = z.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let poly = t * (0.254829592 + t * (-0.284496736
        + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    let erf = 1.0 - poly * (-x * x).exp();
    if z >= 0.0 { 0.5 * (1.0 + erf) } else { 0.5 * (1.0 - erf) }
}

// ---------- Beam benchmark: hex8 and hex20 elements ----------

/// Element nodes in half-element steps, in the local order used below.
fn local_nodes(quadratic: bool) -> Vec<[usize; 3]> {
    let mut v = vec![[0,0,0],[2,0,0],[2,2,0],[0,2,0],
                     [0,0,2],[2,0,2],[2,2,2],[0,2,2]];
    if quadratic {
        v.extend([[1,0,0],[2,1,0],[1,2,0],[0,1,0],[1,0,2],[2,1,2],
                  [1,2,2],[0,1,2],[0,0,1],[2,0,1],[2,2,1],[0,2,1]]);
    }
    v
}

fn shape(quadratic: bool, at: [f64; 3], node: [usize; 3]) -> f64 {
    let s = node.map(|k| k as f64 - 1.0);
    let lin = |k: usize| 1.0 + s[k] * at[k];
    if !quadratic {
        return 0.125 * lin(0) * lin(1) * lin(2);
    }
    match (0..3).find(|&k| s[k] == 0.0) {
        Some(mid) => 0.25 * (0..3).map(|k|
            if k == mid { 1.0 - at[k] * at[k] } else { lin(k) }).product::<f64>(),
        None => 0.125 * lin(0) * lin(1) * lin(2)
            * (s[0] * at[0] + s[1] * at[1] + s[2] * at[2] - 2.0),
    }
}

const BEAM_L: f64 = 10.0;
const BEAM_E: f64 = 30.0e9;
const BEAM_NU: f64 = 0.2;

fn beam_element(quadratic: bool, size: [f64; 3]) -> Vec<Vec<f64>> {
    let nodes = local_nodes(quadratic);
    let nd = nodes.len() * 3;
    let lam = BEAM_E * BEAM_NU / ((1.0 + BEAM_NU) * (1.0 - 2.0 * BEAM_NU));
    let mu = BEAM_E / (2.0 * (1.0 + BEAM_NU));
    let rule: Vec<(f64, f64)> = if quadratic {
        let g = 0.6f64.sqrt();
        vec![(-g, 5.0 / 9.0), (0.0, 8.0 / 9.0), (g, 5.0 / 9.0)]
    } else {
        let g = 1.0 / 3.0f64.sqrt();
        vec![(-g, 1.0), (g, 1.0)]
    };
    let det = size[0] * size[1] * size[2] / 8.0;
    let mut ke = vec![vec![0.0; nd]; nd];
    for &(x, wx) in &rule { for &(y, wy) in &rule { for &(z, wz) in &rule {
        let mut b = vec![[0.0f64; 6]; nd];
        for (c, &node) in nodes.iter().enumerate() {
            // The shape functions are quadratic, so central differences are exact.
            let d: [f64; 3] = std::array::from_fn(|k| {
                let (mut hi, mut lo) = ([x, y, z], [x, y, z]);
                hi[k] += 1e-3; lo[k] -= 1e-3;
                (shape(quadratic, hi, node) - shape(quadratic, lo, node))
                    / 2e-3 * 2.0 / size[k]
            });
            b[3 * c]     = [d[0], 0.0, 0.0, d[1], 0.0, d[2]];
            b[3 * c + 1] = [0.0, d[1], 0.0, d[0], d[2], 0.0];
            b[3 * c + 2] = [0.0, 0.0, d[2], 0.0, d[1], d[0]];
        }
        let wgt = wx * wy * wz * det;
        for j in 0..nd {
            let tr = b[j][0] + b[j][1] + b[j][2];
            let s: [f64; 6] = std::array::from_fn(|r|
                if r < 3 { lam * tr + 2.0 * mu * b[j][r] } else { mu * b[j][r] });
            for i in 0..nd {
                ke[i][j] += wgt * (0..6).map(|r| b[i][r] * s[r]).sum::<f64>();
            }
        }
    }}}
    ke
}

pub struct Beam { pub tip_mm: f64, pub nodes: usize }

/// Tip deflection of a 10 x 1 x 1 m cantilever (30 GPa, 1 MN at the tip).
pub fn beam(quadratic: bool, div: [usize; 3]) -> Beam {
    let size = [BEAM_L / div[0] as f64, 1.0 / div[1] as f64, 1.0 / div[2] as f64];
    let ke = beam_element(quadratic, size);
    let local = local_nodes(quadratic);
    let mut ids = std::collections::BTreeMap::new();
    let mut conn = Vec::new();
    for ex in 0..div[0] { for ey in 0..div[1] { for ez in 0..div[2] {
        conn.push(local.iter().map(|n| {
            let key = [2 * ex + n[0], 2 * ey + n[1], 2 * ez + n[2]];
            let next = ids.len();
            *ids.entry(key).or_insert(next)
        }).collect::<Vec<usize>>());
    }}}
    // Clamp x = 0 and number the free nodes along the beam: a narrow band.
    let mut order = vec![usize::MAX; ids.len()];
    let mut free = 0;
    for (key, &id) in &ids { if key[0] > 0 { order[id] = free; free += 1; } }
    let n = free * 3;
    let mut a = vec![vec![0.0; n + 1]; n];
    for en in &conn {
        for (p, &ip) in en.iter().enumerate() { for (q, &iq) in en.iter().enumerate() {
            if order[ip] == usize::MAX || order[iq] == usize::MAX { continue; }
            for i in 0..3 { for j in 0..3 {
                a[3 * order[ip] + i][3 * order[iq] + j] += ke[3 * p + i][3 * q + j];
            }}
        }}
    }
    let tip: Vec<usize> = ids.iter().filter(|(k, _)| k[0] == 2 * div[0])
        .map(|(_, &id)| 3 * order[id] + 2).collect();
    for &dof in &tip { a[dof][n] -= 1.0e6 / tip.len() as f64; }
    // Symmetric positive definite: elimination without pivoting.
    for col in 0..n {
        for row in col + 1..n {
            let f = a[row][col] / a[col][col];
            if f == 0.0 { continue; }
            let (top, rest) = a.split_at_mut(row);
            for j in col..=n { rest[0][j] -= f * top[col][j]; }
        }
    }
    let mut u = vec![0.0; n];
    for i in (0..n).rev() {
        u[i] = (a[i][n] - (i + 1..n).map(|j| a[i][j] * u[j]).sum::<f64>()) / a[i][i];
    }
    Beam {
        tip_mm: tip.iter().map(|&d| u[d].abs()).sum::<f64>() / tip.len() as f64 * 1000.0,
        nodes: ids.len(),
    }
}

/// Bending-only and bending + shear (Timoshenko) tip deflection, mm.
pub fn beam_theory() -> (f64, f64) {
    let bending = 1.0e6 * BEAM_L.powi(3) / (3.0 * BEAM_E / 12.0) * 1000.0;
    let g = BEAM_E / (2.0 * (1.0 + BEAM_NU));
    (bending, bending + 1.0e6 * BEAM_L / (5.0 / 6.0 * g) * 1000.0)
}

/// Patch test: a uniform stretch must store exactly E/2 per unit volume
/// (with lateral contraction). Returns the relative error for a hex20.
pub fn patch_error() -> f64 {
    let ke = beam_element(true, [2.0, 1.0, 1.5]);
    let size = [2.0, 1.0, 1.5];
    let strain = [1e-3, -BEAM_NU * 1e-3, -BEAM_NU * 1e-3];
    let u: Vec<f64> = local_nodes(true).iter().flat_map(|n|
        (0..3).map(move |k| n[k] as f64 / 2.0 * size[k] * strain[k])).collect();
    let energy: f64 = 0.5 * (0..u.len()).map(|i|
        u[i] * (0..u.len()).map(|j| ke[i][j] * u[j]).sum::<f64>()).sum::<f64>();
    let exact = 0.5 * BEAM_E * 1e-6 * size.iter().product::<f64>();
    (energy / exact - 1.0).abs()
}

// ---------- Wall helpers ----------

/// Two solves, then Richardson extrapolation for second-order elements.
pub struct Refined {
    pub coarse_mm: f64, pub medium_mm: f64, pub refined_mm: f64,
    pub change_pct: f64, pub nodes: f64, pub elements: f64,
}
pub fn refined_crown(p: &Params, w: &Wall3dParams) -> Refined {
    let a = wall3d(p, &coarse(w));
    let b = wall3d(p, &Wall3dParams { density: 2, ..coarse(w) });
    let ratio = (b.na - 1) as f64 / (a.na - 1) as f64;
    let refined = b.crown_disp_mm
        + (b.crown_disp_mm - a.crown_disp_mm) / (ratio * ratio - 1.0);
    Refined {
        coarse_mm: a.crown_disp_mm, medium_mm: b.crown_disp_mm,
        refined_mm: refined,
        change_pct: (refined / b.crown_disp_mm - 1.0) * 100.0,
        nodes: b.total_nodes as f64, elements: (b.elements + b.rock_elements) as f64,
    }
}

/// Solver iterations with block-Jacobi and with the aggregate correction.
pub fn solver_iterations(p: &Params, w: &Wall3dParams, density: usize) -> (f64, f64) {
    let run = |pc| wall3d(p, &Wall3dParams { density, solver_pc: pc, ..coarse(w) })
        .cg_iterations as f64;
    (run(1), run(3))
}

/// Contraction-joint planes and the node pairs that face each other on them.
pub fn joint_pairs(r: &Wall3dResult) -> (f64, f64) {
    let every = ((r.na - 1) / 6).max(2);
    let planes = (r.na - 1) / every;
    (planes as f64, (planes * r.nt * r.nz) as f64)
}

/// Depth reached by 5 % of the reservoir pressure after `years`, m
/// (one-dimensional diffusion: erfc(x / 2 sqrt(ct)) = 0.05).
pub fn pore_front_m(years: f64, thickness_m: f64) -> f64 {
    (2.772 * (PORE_DIFFUSIVITY * years * YEAR_S).sqrt()).min(thickness_m)
}

/// Mean degree of pore-pressure equalisation of a section fed from one face.
pub fn pore_degree(years: f64, thickness_m: f64) -> f64 {
    let tv = PORE_DIFFUSIVITY * years * YEAR_S / (thickness_m * thickness_m);
    1.0 - (0..40).map(|k| {
        let m = std::f64::consts::FRAC_PI_2 * (2 * k + 1) as f64;
        2.0 / (m * m) * (-m * m * tv).exp()
    }).sum::<f64>()
}

pub fn wall_thickness_m(p: &Params) -> f64 { (p.base_width_m * 0.55).max(8.0) }

/// Runner rotation frequency, Hz (13 guide vanes per revolution).
pub fn runner_hz(p: &Params) -> f64 { runner(p).excitation_hz / 13.0 }

/// Energy of one average month with the reservoir held at `level_frac`, GWh.
pub fn month_energy_gwh(p: &Params, level_frac: f64) -> f64 {
    let flow = (p.mean_inflow_m3s - p.env_flow_m3s).clamp(0.0, p.rated_flow_m3s.max(0.0));
    let head = level_frac * p.height_m - p.tailwater_m;
    power_mw(flow, head, 0.90) * 730.0 / 1000.0
}

// ---------- Seismic fragility and hazard ----------

pub struct Fragility {
    pub median_g: f64, pub beta: f64, pub records: f64,
    pub still_mpa: f64, pub slope: f64,
    pub series: Vec<[f64; 2]>,
}
impl Fragility {
    /// Median if the concrete had `strength` times its strength.
    pub fn median_for(&self, p: &Params, strength: f64) -> f64 {
        let limit = |s: f64| (0.45 * p.concrete_strength_mpa.max(5.0) * s
            - self.still_mpa).max(1e-3);
        self.median_g * (limit(strength) / limit(1.0)).powf(1.0 / self.slope)
    }
    pub fn probability(&self, pga: f64) -> f64 {
        if pga <= 0.0 { return 0.0; }
        normal_cdf((pga / self.median_g).ln() / self.beta)
    }
}

/// Fragility from wall time histories. The earthquake part of the peak stress
/// is fitted as c * PGA^b; damage starts at 45 % of the concrete strength.
/// Dispersion combines the scatter of the records with 0.30 for capacity.
pub fn fragility_fit(p: &Params, w: &Wall3dParams, seeds: u64) -> Fragility {
    let limit = 0.45 * p.concrete_strength_mpa.max(5.0);
    let still = wall3d(p, &coarse(w)).max_vm_mpa;
    let levels = [0.1, 0.2, 0.3, 0.5, 0.8];
    let mut pts = Vec::new();
    for seed in 0..seeds { for &pga in &levels {
        let mut cur = coarse(w);
        cur.dyn_on = true;
        cur.pga_g = pga;
        cur.dyn_seed = w.dyn_seed ^ (seed * 7919);
        let rise = (wall3d(p, &cur).dyn_peak_vm_mpa - still).max(1e-3);
        pts.push([pga.ln(), rise.ln()]);
    }}
    let n = pts.len() as f64;
    let mx = pts.iter().map(|q| q[0]).sum::<f64>() / n;
    let my = pts.iter().map(|q| q[1]).sum::<f64>() / n;
    let slope = (pts.iter().map(|q| (q[0] - mx) * (q[1] - my)).sum::<f64>()
        / pts.iter().map(|q| (q[0] - mx).powi(2)).sum::<f64>()).max(0.2);
    let scatter = (pts.iter().map(|q| (q[1] - my - slope * (q[0] - mx)).powi(2))
        .sum::<f64>() / (n - 2.0).max(1.0)).sqrt();
    // A wall already over the limit at rest fails for any shaking.
    let median = if limit <= still { 1e-3 } else {
        (mx + ((limit - still).ln() - my) / slope).exp()
    };
    let mut f = Fragility {
        median_g: median, beta: (scatter * scatter + 0.09).sqrt() / slope,
        records: n, still_mpa: still, slope, series: Vec::new(),
    };
    f.series = levels.iter().map(|&a| [a, f.probability(a)]).collect();
    f
}

pub struct Hazard {
    pub pga_2475: f64, pub annual_failure: f64,
    /// Annual failure probability over the 1-in-10,000 guideline.
    pub risk_index: f64,
}

/// Return period quoted for the design earthquake (2 % in 50 years).
pub const RETURN_YEARS: f64 = 2475.0;

/// The design seismic coefficient is read as the 475-year PGA of a hazard
/// curve with slope k = 2.5; the convolution with the lognormal fragility is
/// Cornell's closed form.
pub fn hazard(p: &Params, w: &Wall3dParams) -> Hazard {
    const K: f64 = 2.5;
    let a475 = p.seismic_g.max(0.0);
    let f = fragility_fit(p, w, 1);
    let annual = if a475 <= 0.0 { 0.0 } else {
        ((f.median_g / a475).powf(-K) / 475.0
            * (0.5 * K * K * f.beta * f.beta).exp()).min(1.0)
    };
    Hazard {
        pga_2475: a475 * (RETURN_YEARS / 475.0).powf(1.0 / K),
        annual_failure: annual, risk_index: annual / 1.0e-4,
    }
}

// ---------- Dispatch under uncertain inflow and price ----------

pub struct StochasticOps {
    pub scenarios: f64, pub mean_musd: f64, pub p10_musd: f64,
    /// Days per year on which the environmental flow was not met (mean).
    pub violations: f64,
    pub mean_price: f64,
}

/// Receding-horizon dispatch over 24 synthetic years of inflow and price.
pub fn stochastic_ops(p: &Params) -> StochasticOps {
    let n = 24;
    let (mut revenue, mut short, mut price) = (Vec::new(), 0.0, 0.0);
    for k in 0..n {
        let env = make_env(p, 31_000 + 977 * k as i64, 365);
        let r = run_mpc(p, &env, 365, 7, 0.7);
        revenue.push(r.revenue / 1.0e6);
        short += (1.0 - r.env_compliance) * 365.0;
        price += env.price.iter().sum::<f64>() / 365.0;
    }
    revenue.sort_by(f64::total_cmp);
    let pos = 0.1 * (n - 1) as f64;
    let i = pos as usize;
    StochasticOps {
        scenarios: n as f64,
        mean_musd: revenue.iter().sum::<f64>() / n as f64,
        p10_musd: revenue[i] + (revenue[i + 1] - revenue[i]) * (pos - i as f64),
        violations: short / n as f64, mean_price: price / n as f64,
    }
}
