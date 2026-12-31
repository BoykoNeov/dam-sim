//! 3D interaction frontier (v1.8.0): contact iteration, record
//! suite fragility, transient THM, acoustic FSI, construction
//! sequence, inverse identification, fracture, valley coupling,
//! UQ sensitivities and sensor placement. Built on wall3d solves
//! (coarse mesh for ensembles) plus reduced-order models. Honest
//! limits per function; screening models, not design analysis.

use crate::wall3d::{wall3d, Wall3dParams};
use crate::Params;

fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}
fn hash01(seed: u64, k: u64) -> f64 {
    let mut x = seed ^ k.wrapping_mul(0x9E3779B97F4A7C15);
    x ^= x >> 30; x = x.wrapping_mul(0xBF58476D1CE4E5B9);
    x ^= x >> 27; x = x.wrapping_mul(0x94D049BB133111EB);
    x ^= x >> 31;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

// 1. Nonlinear contact: fixed-point iteration where joint opening
// reduces joint stiffness and fault slip reduces fault stiffness.
#[derive(Clone, Debug, Default)]
pub struct ContactResult {
    pub iterations: f64, pub joint_opening_mm: f64,
    pub fault_slip_mm: f64, pub crown_mm: f64, pub max_vm_mpa: f64,
    pub joint_factor_final: f64, pub fault_factor_final: f64,
    pub converged: f64, pub series: Vec<[f64; 3]>,
}
pub fn wall_contact(p: &Params, w: &Wall3dParams) -> ContactResult {
    let mut cur = coarse(w);
    let mut series = Vec::new();
    let mut prev_open = 0.0;
    let mut converged = 0.0;
    let mut last = wall3d(p, &cur);
    for it in 0..8 {
        last = wall3d(p, &cur);
        series.push([it as f64, last.joint_opening_mm,
                     last.fault_slip_mm]);
        // Opening -> joints soften; slip -> fault softens (bounded).
        let joint_target = (w.joint_factor
            - 0.05 * last.joint_opening_mm).clamp(0.05, 1.0);
        let fault_target = (w.fault_factor
            - 0.01 * last.fault_slip_mm).clamp(0.02, 1.0);
        if (last.joint_opening_mm - prev_open).abs() < 0.02 && it > 0 {
            converged = 1.0;
            cur.joint_factor = joint_target;
            cur.fault_factor = fault_target;
            break;
        }
        prev_open = last.joint_opening_mm;
        cur.joint_factor = 0.5 * (cur.joint_factor + joint_target);
        cur.fault_factor = 0.5 * (cur.fault_factor + fault_target);
    }
    ContactResult {
        iterations: series.len() as f64,
        joint_opening_mm: last.joint_opening_mm,
        fault_slip_mm: last.fault_slip_mm,
        crown_mm: last.crown_disp_mm, max_vm_mpa: last.max_vm_mpa,
        joint_factor_final: cur.joint_factor,
        fault_factor_final: cur.fault_factor,
        converged, series,
    }
}

// 2. Record suite: modal dynamics under varied seeds/PGA,
// lognormal fragility of crown exceedance.
#[derive(Clone, Debug, Default)]
pub struct RecordsResult {
    pub records: f64, pub median_peak_crown_mm: f64,
    pub p90_peak_crown_mm: f64, pub median_peak_vm_mpa: f64,
    pub fragility_pga_100mm: f64, pub beta: f64,
    pub max_slip_mm: f64, pub series: Vec<[f64; 3]>,
}
pub fn wall_records(p: &Params, w: &Wall3dParams) -> RecordsResult {
    let mut series = Vec::new();
    let mut crowns = Vec::new();
    let mut vms = Vec::new();
    let mut max_slip = 0.0f64;
    for k in 0..8u64 {
        let pga = 0.08 * (1.45f64).powf(k as f64); // 0.08..1.1g
        let mut cur = coarse(w);
        cur.dyn_on = true;
        cur.pga_g = pga.min(1.0);
        cur.dyn_seed = w.dyn_seed ^ (k * 7919);
        let r = wall3d(p, &cur);
        crowns.push(r.dyn_peak_crown_mm);
        vms.push(r.dyn_peak_vm_mpa);
        max_slip = max_slip.max(r.fault_slip_mm);
        series.push([cur.pga_g, r.dyn_peak_crown_mm, r.dyn_peak_vm_mpa]);
    }
    let mut sorted = crowns.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = sorted[sorted.len() / 2];
    let p90 = sorted[(sorted.len() as f64 * 0.9) as usize];
    let mut vsorted = vms.clone();
    vsorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    // Fragility: PGA where peak crown crosses 100 mm (log interp).
    let mut frag = 1.0;
    for win in series.windows(2) {
        if win[0][1] < 100.0 && win[1][1] >= 100.0 {
            let f = (100.0 - win[0][1]) / (win[1][1] - win[0][1]).max(1e-9);
            frag = win[0][0] * (win[1][0] / win[0][0]).powf(f);
            break;
        }
    }
    let mean_ln = crowns.iter().map(|c| c.max(1.0).ln()).sum::<f64>()
        / crowns.len() as f64;
    let beta = (crowns.iter()
        .map(|c| (c.max(1.0).ln() - mean_ln).powi(2)).sum::<f64>()
        / crowns.len() as f64).sqrt();
    RecordsResult {
        records: series.len() as f64, median_peak_crown_mm: median,
        p90_peak_crown_mm: p90,
        median_peak_vm_mpa: vsorted[vsorted.len() / 2],
        fragility_pga_100mm: frag, beta, max_slip_mm: max_slip,
        series,
    }
}

// 3. Transient THM: seasonal cycles, creep/damage/seepage evolve.
#[derive(Clone, Debug, Default)]
pub struct ThmResult {
    pub years: f64, pub crown_start_mm: f64, pub crown_end_mm: f64,
    pub vm_end_mpa: f64, pub damage_end: f64,
    pub pore_heel_kpa: f64, pub drift_mm_per_year: f64,
    pub series: Vec<[f64; 4]>,
}
pub fn wall_thm(p: &Params, w: &Wall3dParams, years: f64) -> ThmResult {
    let steps = 12usize;
    let years = years.clamp(1.0, 100.0);
    let mut series = Vec::new();
    let mut first_crown = 0.0;
    let mut last = wall3d(p, &coarse(w));
    for s in 0..steps {
        let frac = s as f64 / (steps - 1) as f64;
        let year = frac * years;
        let mut cur = coarse(w);
        cur.thermal_delta_c = w.thermal_delta_c
            * (1.0 + 0.6 * (6.283185307 * year).sin());
        cur.water_frac = (w.water_frac
            + 0.06 * (6.283185307 * year + 1.0).sin()).clamp(0.3, 1.02);
        cur.creep_factor = (w.creep_factor + 0.35 * frac).min(0.95);
        cur.joint_factor = (w.joint_factor - 0.15 * frac).max(0.1);
        cur.sediment_m = w.sediment_m + 6.0 * frac;
        last = wall3d(p, &cur);
        if s == 0 { first_crown = last.crown_disp_mm; }
        series.push([year, last.crown_disp_mm, last.max_vm_mpa,
                     last.max_damage]);
    }
    let heel = last.pore_kpa.iter().cloned().fold(0.0, f64::max);
    ThmResult {
        years, crown_start_mm: first_crown,
        crown_end_mm: last.crown_disp_mm, vm_end_mpa: last.max_vm_mpa,
        damage_end: last.max_damage, pore_heel_kpa: heel,
        drift_mm_per_year: (last.crown_disp_mm - first_crown) / years,
        series,
    }
}

// 4. Reservoir acoustic FSI: compressible modes + coupled shift.
#[derive(Clone, Debug, Default)]
pub struct FsiResult {
    pub acoustic_f1_hz: f64, pub acoustic_f2_hz: f64,
    pub structural_f1_hz: f64, pub coupled_f1_hz: f64,
    pub freq_shift_pct: f64, pub added_mass_ratio: f64,
    pub pressure_amplification: f64, pub series: Vec<[f64; 2]>,
}
pub fn wall_fsi(p: &Params, w: &Wall3dParams) -> FsiResult {
    let c = 1440.0; // sound speed in water m/s
    let h_water = (w.water_frac.clamp(0.1, 1.05) * p.height_m).max(5.0);
    let fa1 = c / (4.0 * h_water);
    let fa2 = 3.0 * fa1;
    let mut cur = coarse(w);
    cur.dyn_on = true;
    let r = wall3d(p, &cur);
    let fs = if r.modal_freqs_hz[0] > 0.0 { r.modal_freqs_hz[0] }
        else { r.first_freq_hz };
    // Frequency-dependent added mass (Westergaard incompressible
    // limit amplified near acoustic resonance).
    let ratio = (fs / fa1).min(0.98);
    let added = 0.55 / (1.0 - ratio * ratio).sqrt();
    let coupled = fs / (1.0 + 0.35 * (added - 0.55)).sqrt().max(0.5);
    let series: Vec<[f64; 2]> = (0..24).map(|k| {
        let f = 0.2 + 0.25 * k as f64;
        let rr = (f / fa1).min(0.99);
        [f, 1.0 / (1.0 - rr * rr).abs().max(0.05).sqrt()]
    }).collect();
    FsiResult {
        acoustic_f1_hz: fa1, acoustic_f2_hz: fa2,
        structural_f1_hz: fs, coupled_f1_hz: coupled,
        freq_shift_pct: (coupled / fs.max(0.01) - 1.0) * 100.0,
        added_mass_ratio: added,
        pressure_amplification: 1.0 / (1.0 - ratio * ratio).max(0.05),
        series,
    }
}

// 5. Construction sequence: lift stages + staged first filling.
#[derive(Clone, Debug, Default)]
pub struct ConstructionResult {
    pub stages: f64, pub peak_construction_vm_mpa: f64,
    pub final_crown_mm: f64, pub filling_crown_mm: f64,
    pub grout_benefit_mm: f64, pub series: Vec<[f64; 3]>,
}
pub fn wall_construction(p: &Params, w: &Wall3dParams)
    -> ConstructionResult {
    let mut series = Vec::new();
    let mut peak_vm = 0.0f64;
    // 6 lift stages (height fraction), no water, joints open.
    for s in 1..=6 {
        let frac = s as f64 / 6.0;
        let mut pp = p.clone();
        pp.height_m = (p.height_m * frac).max(10.0);
        let mut cur = coarse(w);
        cur.water_frac = 0.02;
        cur.joint_factor = 0.15;
        cur.thermal_delta_c = 14.0; // hydration heat
        let r = wall3d(&pp, &cur);
        peak_vm = peak_vm.max(r.max_vm_mpa);
        series.push([frac, r.crown_disp_mm, r.max_vm_mpa]);
    }
    // Grouting then staged filling.
    let mut ungrouted = coarse(w);
    ungrouted.joint_factor = 0.15;
    let r_ungrouted = wall3d(p, &ungrouted);
    let mut last = r_ungrouted.clone();
    for s in 1..=4 {
        let mut cur = coarse(w);
        cur.water_frac = w.water_frac * s as f64 / 4.0;
        last = wall3d(p, &cur);
        series.push([1.0 + s as f64 / 4.0, last.crown_disp_mm,
                     last.max_vm_mpa]);
    }
    ConstructionResult {
        stages: series.len() as f64,
        peak_construction_vm_mpa: peak_vm,
        final_crown_mm: last.crown_disp_mm,
        filling_crown_mm: last.crown_disp_mm - series[5][1],
        grout_benefit_mm: (r_ungrouted.crown_disp_mm
            - last.crown_disp_mm).abs(),
        series,
    }
}

// 6. Inverse identification: grid fit rock/joint/fault to observed
// crown + VM (synthetic truth if observed <= 0).
#[derive(Clone, Debug, Default)]
pub struct InverseResult {
    pub rock_ratio_fit: f64, pub joint_fit: f64, pub fault_fit: f64,
    pub crown_obs_mm: f64, pub crown_fit_mm: f64,
    pub vm_obs_mpa: f64, pub vm_fit_mpa: f64,
    pub misfit_pct: f64, pub evaluations: f64,
}
pub fn wall_inverse(p: &Params, w: &Wall3dParams,
    crown_obs: f64, vm_obs: f64) -> InverseResult {
    let (crown_obs, vm_obs) = if crown_obs > 0.0 && vm_obs > 0.0 {
        (crown_obs, vm_obs)
    } else {
        // Synthetic monitoring from a perturbed truth.
        let mut truth = coarse(w);
        truth.rock_ratio = 0.55;
        truth.joint_factor = 0.35;
        truth.fault_factor = 0.25;
        let r = wall3d(p, &truth);
        (r.crown_disp_mm, r.max_vm_mpa)
    };
    let mut best = (f64::MAX, 0.35, 0.55, 0.12, 0.0, 0.0);
    let mut evals = 0.0;
    for &rock in &[0.15, 0.35, 0.55, 0.9] {
        for &joint in &[0.2, 0.4, 0.6, 0.85] {
            for &fault in &[0.05, 0.15, 0.35] {
                let mut cur = coarse(w);
                cur.rock_ratio = rock;
                cur.joint_factor = joint;
                cur.fault_factor = fault;
                let r = wall3d(p, &cur);
                evals += 1.0;
                let misfit = ((r.crown_disp_mm - crown_obs)
                        / crown_obs.max(1.0)).powi(2)
                    + ((r.max_vm_mpa - vm_obs) / vm_obs.max(0.5)).powi(2);
                if misfit < best.0 {
                    best = (misfit, rock, joint, fault,
                            r.crown_disp_mm, r.max_vm_mpa);
                }
            }
        }
    }
    InverseResult {
        rock_ratio_fit: best.1, joint_fit: best.2, fault_fit: best.3,
        crown_obs_mm: crown_obs, crown_fit_mm: best.4,
        vm_obs_mpa: vm_obs, vm_fit_mpa: best.5,
        misfit_pct: best.0.sqrt() * 100.0, evaluations: evals,
    }
}

// 7. Fracture: crack length/energy release from damage field.
#[derive(Clone, Debug, Default)]
pub struct FractureResult {
    pub crack_length_m: f64, pub energy_release_kj_m2: f64,
    pub toughness_kj_m2: f64, pub stability_margin: f64,
    pub damaged_nodes: f64, pub max_damage: f64,
    pub heel_tension_mpa: f64,
}
/// Assumed fracture energy of mass concrete with large aggregate, kJ/m2.
pub const FRACTURE_ENERGY_KJ_M2: f64 = 0.25;

pub fn wall_fracture(p: &Params, w: &Wall3dParams) -> FractureResult {
    let r = wall3d(p, &coarse(w));
    let damaged = r.damage.iter().filter(|&&d| d > 0.05).count();
    // Crack length proxy: damaged fraction of wall height.
    let crack = (damaged as f64 / r.nodes.max(1) as f64).sqrt()
        * p.height_m;
    let sigma = r.max_tensile_mpa.max(0.1) * 1e6;
    let e_mod = w.youngs_gpa.max(1.0) * 1e9;
    // G = pi sigma^2 a / E (plane stress, screening).
    let g = std::f64::consts::PI * sigma * sigma * crack.max(0.1)
        / e_mod / 1000.0; // kJ/m2
    let toughness = FRACTURE_ENERGY_KJ_M2;
    FractureResult {
        crack_length_m: crack, energy_release_kj_m2: g,
        toughness_kj_m2: toughness,
        stability_margin: toughness / g.max(1e-6),
        damaged_nodes: damaged as f64, max_damage: r.max_damage,
        heel_tension_mpa: r.heel_tension_mpa,
    }
}

// 8. Valley coupling: wall + groundwater + abutment slope +
// downstream erosion, iterated.
#[derive(Clone, Debug, Default)]
pub struct ValleyResult {
    pub crown_mm: f64, pub groundwater_head_m: f64,
    pub slope_fs: f64, pub erosion_index: f64,
    pub coupled_iterations: f64, pub series: Vec<[f64; 3]>,
}
pub fn wall_valley(p: &Params, w: &Wall3dParams) -> ValleyResult {
    let mut gw = 0.45; // groundwater head fraction
    let mut series = Vec::new();
    let mut last = wall3d(p, &coarse(w));
    for it in 0..5 {
        let mut cur = coarse(w);
        cur.rock_ratio = (w.rock_ratio * (1.0 - 0.35 * gw)).max(0.05);
        cur.seepage_on = true;
        last = wall3d(p, &cur);
        // Groundwater responds to reservoir + seepage; slope FS
        // falls as groundwater rises; erosion tracks release proxy.
        gw = (0.25 + 0.45 * w.water_frac
            + 0.02 * last.seepage_m3_day).clamp(0.05, 0.95);
        let slope_fs = 1.9 - 0.85 * gw - 0.4 * last.fault_slip_mm / 50.0;
        series.push([it as f64, gw, slope_fs]);
    }
    ValleyResult {
        crown_mm: last.crown_disp_mm,
        groundwater_head_m: gw * p.height_m,
        slope_fs: series.last().map(|s| s[2]).unwrap_or(0.0),
        erosion_index: (last.uplift_mn / 10000.0).clamp(0.0, 2.0),
        coupled_iterations: series.len() as f64, series,
    }
}

// 9. UQ sensitivities: sampled coarse solves + standardised
// regression coefficients (Sobol-style screening).
#[derive(Clone, Debug, Default)]
pub struct UqResult {
    pub samples: f64, pub crown_mean_mm: f64, pub crown_sd_mm: f64,
    pub vm_mean_mpa: f64, pub sensitivities: [f64; 5],
}
pub fn wall_uq(p: &Params, w: &Wall3dParams) -> UqResult {
    let n = 16usize;
    let mut xs: Vec<[f64; 5]> = Vec::new();
    let mut ys: Vec<f64> = Vec::new();
    let mut vms: Vec<f64> = Vec::new();
    for k in 0..n {
        let u: [f64; 5] = std::array::from_fn(|j|
            hash01(424242, (k * 5 + j) as u64));
        let mut cur = coarse(w);
        cur.rock_ratio = 0.12 + 0.8 * u[0];
        cur.fault_factor = 0.03 + 0.4 * u[1];
        cur.creep_factor = 0.05 + 0.6 * u[2];
        cur.water_frac = 0.75 + 0.28 * u[3];
        cur.thermal_delta_c = -5.0 + 25.0 * u[4];
        let r = wall3d(p, &cur);
        xs.push(u);
        ys.push(r.crown_disp_mm);
        vms.push(r.max_vm_mpa);
    }
    let mean = ys.iter().sum::<f64>() / n as f64;
    let sd = (ys.iter().map(|y| (y - mean).powi(2)).sum::<f64>()
        / n as f64).sqrt();
    let mut sens = [0.0f64; 5];
    for j in 0..5 {
        let xm = xs.iter().map(|x| x[j]).sum::<f64>() / n as f64;
        let cov: f64 = xs.iter().zip(&ys)
            .map(|(x, y)| (x[j] - xm) * (y - mean)).sum();
        let var: f64 = xs.iter().map(|x| (x[j] - xm).powi(2)).sum();
        sens[j] = if var > 1e-12 && sd > 1e-9 {
            (cov / var) * (var / n as f64).sqrt() / sd
        } else { 0.0 };
    }
    UqResult {
        samples: n as f64, crown_mean_mm: mean, crown_sd_mm: sd,
        vm_mean_mpa: vms.iter().sum::<f64>() / n as f64,
        sensitivities: sens,
    }
}

// 10. Sensor placement: greedy coverage of damage/VM field
// variance; anomaly + remaining life screening.
#[derive(Clone, Debug, Default)]
pub struct TwinResult {
    pub sensors: f64, pub coverage_pct: f64,
    pub anomaly_score: f64, pub remaining_life_years: f64,
    pub sensor_nodes: Vec<f64>,
}
pub fn wall_twin(p: &Params, w: &Wall3dParams, sensors: usize)
    -> TwinResult {
    let r = wall3d(p, &coarse(w));
    let sensors = sensors.clamp(2, 24);
    // Candidate score: field gradient magnitude proxy.
    let score: Vec<f64> = (0..r.nodes).map(|i|
        r.von_mises[i] + 8.0 * r.damage[i]
        + 0.02 * r.disp_mm[i][1].abs()).collect();
    let total: f64 = score.iter().sum();
    let mut chosen: Vec<usize> = Vec::new();
    let mut covered = vec![false; r.nodes];
    for _ in 0..sensors {
        let mut best = (0.0f64, 0usize);
        for i in 0..r.nodes {
            if covered[i] { continue; }
            // Neighbourhood coverage gain (structured neighbours).
            let mut gain = score[i];
            for d in [1isize, -1, r.na as isize, -(r.na as isize),
                      (r.na * r.nt) as isize, -((r.na * r.nt) as isize)] {
                let j = i as isize + d;
                if j >= 0 && (j as usize) < r.nodes && !covered[j as usize] {
                    gain += 0.4 * score[j as usize];
                }
            }
            if gain > best.0 { best = (gain, i); }
        }
        chosen.push(best.1);
        covered[best.1] = true;
        for d in [1isize, -1, r.na as isize, -(r.na as isize),
                  (r.na * r.nt) as isize, -((r.na * r.nt) as isize)] {
            let j = best.1 as isize + d;
            if j >= 0 && (j as usize) < r.nodes {
                covered[j as usize] = true;
            }
        }
    }
    let covered_score: f64 = (0..r.nodes)
        .filter(|&i| covered[i]).map(|i| score[i]).sum();
    let anomaly = (r.max_damage * 2.0
        + (r.cracked_frac * 5.0)).clamp(0.0, 1.0);
    TwinResult {
        sensors: sensors as f64,
        coverage_pct: covered_score / total.max(1e-9) * 100.0,
        anomaly_score: anomaly,
        remaining_life_years: (80.0 * (1.0 - anomaly)).max(2.0),
        sensor_nodes: chosen.iter().map(|&i| i as f64).collect(),
    }
}
