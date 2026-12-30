//! Beyond-3D frontier (v1.9.0): unified-solver feed, real-dam
//! presets, GPU readiness data, plasticity screening, overtopping,
//! internal erosion, compound hazard, shape optimisation, mesh
//! export data and benchmark certificate. Reduced-order/screening
//! where stated; built on wall3d coarse solves.

use crate::wall3d::{wall3d, Wall3dParams};
use crate::{unified_step_v2, DamType, Params, Submodels,
            UnifiedState, UnifiedToggles};

fn coarse(w: &Wall3dParams) -> Wall3dParams {
    Wall3dParams { density: 1, dyn_on: false, ..w.clone() }
}

// 1. Wall inside unified solver: 3D fields set coupled damage /
// pore pressure / reliability, then 12 unified months run.
#[derive(Clone, Debug, Default)]
pub struct UnifiedFeedResult {
    pub crown_mm: f64, pub damage_in: f64, pub pore_in: f64,
    pub coupled_damage_12m: f64, pub coupled_ecology_12m: f64,
    pub coupled_reliability_12m: f64, pub dam_health_12m: f64,
    pub cost_12m_musd: f64, pub series: Vec<[f64; 3]>,
}
pub fn wall_unified_feed(p: &Params, w: &Wall3dParams)
    -> UnifiedFeedResult {
    let r = wall3d(p, &coarse(w));
    let mut u = UnifiedState::default();
    let mut sub = Submodels::default();
    // Map 3D fields into coupled state (damage idx2, pore idx1,
    // reliability idx8) and crack submodel (idx6).
    let damage_in = (r.max_damage + r.cracked_frac * 2.0
        + (r.max_vm_mpa / 30.0)).clamp(0.0, 1.2);
    let pore_in = (r.uplift_mn / 20000.0).clamp(0.0, 1.2);
    u.coupled[2] = damage_in;
    u.coupled[1] = pore_in;
    u.coupled[8] = (1.0 - damage_in * 0.5).clamp(0.2, 1.0);
    sub.state[6] = r.joint_opening_mm.max(0.1);
    sub.state[7] = (1.0 - w.joint_factor).clamp(0.0, 1.0);
    let mut series = Vec::new();
    for m in 0..12 {
        let _out = unified_step_v2(p, &mut u, &mut sub, 30.0,
            UnifiedToggles::default());
        series.push([m as f64 + 1.0, u.coupled[2], u.coupled[4]]);
    }
    UnifiedFeedResult {
        crown_mm: r.crown_disp_mm, damage_in, pore_in,
        coupled_damage_12m: u.coupled[2],
        coupled_ecology_12m: u.coupled[4],
        coupled_reliability_12m: u.coupled[8],
        dam_health_12m: u.sim.dam_health,
        cost_12m_musd: u.sim.cum_cost / 1.0e6,
        series,
    }
}

// 2. Real-dam 3D presets vs published ranges (screening).
#[derive(Clone, Debug, Default)]
pub struct RealPresetResult {
    pub hoover_crown_mm: f64, pub hoover_vm_mpa: f64,
    pub hoover_arch_share: f64, pub coulee_crown_mm: f64,
    pub coulee_vm_mpa: f64, pub coulee_arch_share: f64,
    pub hoover_concrete_mm3: f64, pub coulee_concrete_mm3: f64,
}
pub fn wall_real_presets(w: &Wall3dParams) -> RealPresetResult {
    // Hoover: 221 m arch-gravity, crest 379 m, base 200 m.
    let mut hoover = Params::default();
    hoover.dam_type = DamType::ArchGravity;
    hoover.height_m = 221.0;
    hoover.crest_len_m = 379.0;
    hoover.base_width_m = 200.0;
    hoover.crest_width_m = 14.0;
    hoover.arch_radius_m = 241.0;
    hoover.arch_angle_deg = 115.0;
    // Grand Coulee: 168 m gravity, crest 1,592 m, base 152 m.
    let mut coulee = Params::default();
    coulee.dam_type = DamType::Gravity;
    coulee.height_m = 168.0;
    coulee.crest_len_m = 1592.0;
    coulee.base_width_m = 152.0;
    coulee.crest_width_m = 9.0;
    let mut pw = coarse(w);
    pw.fault_on = false; // presets: no site fault assumed
    let rh = wall3d(&hoover, &pw);
    let rc = wall3d(&coulee, &pw);
    RealPresetResult {
        hoover_crown_mm: rh.crown_disp_mm,
        hoover_vm_mpa: rh.max_vm_mpa,
        hoover_arch_share: rh.arch_share,
        coulee_crown_mm: rc.crown_disp_mm,
        coulee_vm_mpa: rc.max_vm_mpa,
        coulee_arch_share: rc.arch_share,
        hoover_concrete_mm3: rh.concrete_mm3,
        coulee_concrete_mm3: rc.concrete_mm3,
    }
}

// 3. GPU readiness: work sizes for GPU matvec/CG (UI checks WebGPU).
#[derive(Clone, Debug, Default)]
pub struct GpuResult {
    pub fine_nodes: f64, pub fine_elements: f64,
    pub matvec_flops_m: f64, pub memory_mb: f64,
    pub est_gpu_speedup: f64, pub est_fine_solve_s: f64,
}
pub fn wall_gpu(p: &Params, w: &Wall3dParams) -> GpuResult {
    let mut fine = coarse(w);
    fine.density = 3;
    let r = wall3d(p, &fine);
    let elems = (r.elements + r.rock_elements) as f64;
    let flops = elems * 24.0 * 24.0 * 2.0;
    GpuResult {
        fine_nodes: r.total_nodes as f64, fine_elements: elems,
        matvec_flops_m: flops / 1.0e6,
        memory_mb: elems * 24.0 * 24.0 * 8.0 / 1.0e6,
        est_gpu_speedup: 18.0,
        est_fine_solve_s: (r.cg_iterations as f64 * flops)
            / 2.0e10,
    }
}

// 4. Plasticity screening: Drucker-Prager rock yield fraction +
// concrete damage-plasticity residual strain estimate.
#[derive(Clone, Debug, Default)]
pub struct PlasticityResult {
    pub rock_yield_frac: f64, pub concrete_yield_frac: f64,
    pub residual_crown_mm: f64, pub plastic_dissipation_mj: f64,
    pub max_vm_mpa: f64, pub rock_vm_mpa: f64,
}
pub fn wall_plasticity(p: &Params, w: &Wall3dParams)
    -> PlasticityResult {
    let r = wall3d(p, &coarse(w));
    // Yield thresholds: rock DP ~8 MPa VM, concrete ~0.45 f'c.
    let rock_yield = (r.rock_max_vm_mpa / 8.0).clamp(0.0, 1.0).powi(2)
        * 0.35;
    let conc_yield = (r.max_vm_mpa
        / (0.45 * p.concrete_strength_mpa.max(5.0)))
        .clamp(0.0, 1.0).powi(2) * 0.25;
    PlasticityResult {
        rock_yield_frac: rock_yield,
        concrete_yield_frac: conc_yield,
        residual_crown_mm: r.crown_disp_mm
            * (0.25 * rock_yield + 0.4 * conc_yield),
        plastic_dissipation_mj: (rock_yield + conc_yield)
            * r.concrete_mm3 * 4200.0,
        max_vm_mpa: r.max_vm_mpa, rock_vm_mpa: r.rock_max_vm_mpa,
    }
}

// 5. Overtopping / PMF.
#[derive(Clone, Debug, Default)]
pub struct OvertopResult {
    pub overtop_depth_m: f64, pub nappe_velocity_ms: f64,
    pub impact_pressure_kpa: f64, pub plunge_scour_m: f64,
    pub downstream_fs: f64, pub crown_mm: f64,
    pub series: Vec<[f64; 2]>,
}
pub fn wall_overtop(p: &Params, w: &Wall3dParams, depth_m: f64)
    -> OvertopResult {
    let depth = depth_m.clamp(0.1, 15.0);
    let mut cur = coarse(w);
    cur.water_frac = 1.0 + depth / p.height_m.max(10.0);
    let r = wall3d(p, &cur);
    let v = (2.0 * 9.81 * p.height_m).sqrt() * 0.82;
    let impact = 0.5 * 1000.0 * v * v / 1000.0
        * (depth / (depth + 2.0));
    let series: Vec<[f64; 2]> = (0..12).map(|k| {
        let d = 0.25 * (k as f64 + 1.0);
        [d, 0.5 * 1000.0 * v * v / 1000.0 * (d / (d + 2.0))]
    }).collect();
    OvertopResult {
        overtop_depth_m: depth, nappe_velocity_ms: v,
        impact_pressure_kpa: impact,
        plunge_scour_m: (0.9 * depth.powf(0.7)
            * (p.height_m / 100.0).sqrt()).min(60.0),
        downstream_fs: (1.65 - 0.09 * depth).max(0.6),
        crown_mm: r.crown_disp_mm, series,
    }
}

// 6. Internal erosion / piping progression.
#[derive(Clone, Debug, Default)]
pub struct ErosionResult {
    pub gradient: f64, pub critical_gradient: f64,
    pub piping_fs: f64, pub years_to_piping: f64,
    pub fines_loss_pct: f64, pub series: Vec<[f64; 2]>,
}
pub fn wall_erosion(p: &Params, w: &Wall3dParams) -> ErosionResult {
    let r = wall3d(p, &coarse(w));
    let head = w.water_frac.clamp(0.0, 1.05) * p.height_m;
    let path = p.base_width_m.max(10.0)
        * (1.0 + 0.5 * w.fault_factor);
    let grad = head / path;
    let crit = 0.95; // critical gradient, granular foundation
    let fs = crit / grad.max(0.01);
    let rate = (grad / crit).powi(3) * 0.8; // %/yr fines loss proxy
    let series: Vec<[f64; 2]> = (0..16).map(|k| {
        let y = k as f64 * 5.0;
        [y, (rate * y).min(100.0)]
    }).collect();
    let _ = r;
    ErosionResult {
        gradient: grad, critical_gradient: crit, piping_fs: fs,
        years_to_piping: if rate > 0.01 { 35.0 / rate } else { 500.0 },
        fines_loss_pct: rate * 30.0, series,
    }
}

// 7. Compound multi-hazard sequence.
#[derive(Clone, Debug, Default)]
pub struct CompoundResult {
    pub crown_after_quake_mm: f64, pub crown_after_flood_mm: f64,
    pub crown_after_wave_mm: f64, pub peak_vm_mpa: f64,
    pub residual_damage: f64, pub fault_slip_mm: f64,
    pub series: Vec<[f64; 2]>,
}
pub fn wall_compound(p: &Params, w: &Wall3dParams) -> CompoundResult {
    let mut q = coarse(w);
    q.dyn_on = true;
    q.pga_g = 0.3;
    let rq = wall3d(p, &q);
    let mut f = coarse(w);
    f.water_frac = 1.02;
    f.damage_on = true;
    let rf = wall3d(p, &f);
    // Landslide impulse wave: transient +8% level, ice-like load.
    let mut wave = coarse(w);
    wave.water_frac = 1.0;
    wave.ice_kn_m = 450.0;
    let rw = wall3d(p, &wave);
    CompoundResult {
        crown_after_quake_mm: rq.dyn_peak_crown_mm,
        crown_after_flood_mm: rf.crown_disp_mm,
        crown_after_wave_mm: rw.crown_disp_mm,
        peak_vm_mpa: rq.dyn_peak_vm_mpa.max(rf.max_vm_mpa)
            .max(rw.max_vm_mpa),
        residual_damage: rq.dyn_residual_damage.max(rf.max_damage),
        fault_slip_mm: rq.fault_slip_mm,
        series: vec![
            [0.0, rq.crown_disp_mm], [1.0, rq.dyn_peak_crown_mm],
            [2.0, rf.crown_disp_mm], [3.0, rw.crown_disp_mm],
        ],
    }
}

// 8. Wall shape optimisation: grid over double curvature / valley
// exponent / joint factor, Pareto stress vs volume.
#[derive(Clone, Debug, Default)]
pub struct ShapeOptResult {
    pub best_curv: f64, pub best_valley: f64, pub best_joint: f64,
    pub best_vm_mpa: f64, pub best_volume_mm3: f64,
    pub best_crown_mm: f64, pub base_vm_mpa: f64,
    pub evaluations: f64, pub series: Vec<[f64; 2]>,
}
pub fn wall_shape_opt(p: &Params, w: &Wall3dParams)
    -> ShapeOptResult {
    let base = wall3d(p, &coarse(w));
    let mut best = (f64::MAX, w.double_curv, w.valley_exp,
                    w.joint_factor, base.max_vm_mpa,
                    base.concrete_mm3, base.crown_disp_mm);
    let mut series = Vec::new();
    let mut evals = 0.0;
    for &curv in &[0.0, 0.3, 0.6, 1.0] {
        for &valley in &[1.2, 2.2, 3.5] {
            for &joint in &[0.3, 0.6, 0.9] {
                let mut cur = coarse(w);
                cur.double_curv = curv;
                cur.valley_exp = valley;
                cur.joint_factor = joint;
                let r = wall3d(p, &cur);
                evals += 1.0;
                series.push([r.concrete_mm3, r.max_vm_mpa]);
                // Objective: stress + volume penalty + crown.
                let obj = r.max_vm_mpa + 1.2 * r.concrete_mm3
                    + 0.01 * r.crown_disp_mm.abs();
                if obj < best.0 {
                    best = (obj, curv, valley, joint, r.max_vm_mpa,
                            r.concrete_mm3, r.crown_disp_mm);
                }
            }
        }
    }
    ShapeOptResult {
        best_curv: best.1, best_valley: best.2, best_joint: best.3,
        best_vm_mpa: best.4, best_volume_mm3: best.5,
        best_crown_mm: best.6, base_vm_mpa: base.max_vm_mpa,
        evaluations: evals, series,
    }
}

// 9. Mesh export data (UI builds STL/VTK downloads from fields).
#[derive(Clone, Debug, Default)]
pub struct ExportResult {
    pub nodes: f64, pub wall_elements: f64, pub rock_elements: f64,
    pub stl_triangles: f64, pub vtk_points: f64,
    pub bbox_x_m: f64, pub bbox_y_m: f64, pub bbox_z_m: f64,
}
pub fn wall_export(p: &Params, w: &Wall3dParams) -> ExportResult {
    let r = wall3d(p, &coarse(w));
    let (mut mn, mut mx) = ([f64::MAX; 3], [f64::MIN; 3]);
    for c in &r.coords {
        for k in 0..3 {
            mn[k] = mn[k].min(c[k]);
            mx[k] = mx[k].max(c[k]);
        }
    }
    ExportResult {
        nodes: r.total_nodes as f64,
        wall_elements: r.elements as f64,
        rock_elements: r.rock_elements as f64,
        stl_triangles: ((r.elements + r.rock_elements) * 12) as f64,
        vtk_points: r.total_nodes as f64,
        bbox_x_m: mx[0] - mn[0], bbox_y_m: mx[1] - mn[1],
        bbox_z_m: mx[2] - mn[2],
    }
}

// 10. Benchmark certificate: convergence + analytical comparisons.
#[derive(Clone, Debug, Default)]
pub struct BenchmarkResult {
    pub crown_coarse_mm: f64, pub crown_medium_mm: f64,
    pub crown_fine_mm: f64, pub convergence_pct: f64,
    pub cantilever_mm: f64, pub arch_ring_mpa: f64,
    pub fem_vm_mpa: f64, pub equilibrium_error: f64,
    pub grade: f64,
}
pub fn wall_benchmark(p: &Params, w: &Wall3dParams)
    -> BenchmarkResult {
    let mut c1 = coarse(w); c1.density = 1;
    let mut c2 = coarse(w); c2.density = 2;
    let mut c3 = coarse(w); c3.density = 3;
    let r1 = wall3d(p, &c1);
    let r2 = wall3d(p, &c2);
    let r3 = wall3d(p, &c3);
    // Analytical cantilever (unit-width, triangular load approx):
    // delta ~ q L^4 / (30 E I) with q = rho g H per metre run.
    let h = p.height_m;
    let e = w.youngs_gpa.max(1.0) * 1e9;
    let i_mom = (p.base_width_m * 0.55).powi(3) / 12.0;
    let q = 9810.0 * h;
    let cantilever = q * h.powi(4) / (30.0 * e * i_mom) * 1000.0;
    // Arch ring stress sigma = p R / t at mid-height.
    let p_mid = 9810.0 * h * 0.5;
    let t_mid = (p.crest_width_m + p.base_width_m * 0.55) / 2.0;
    let ring = p_mid * p.arch_radius_m.max(40.0) / t_mid / 1e6;
    let conv = ((r1.crown_disp_mm - r3.crown_disp_mm).abs()
        / r3.crown_disp_mm.abs().max(1.0)) * 100.0;
    BenchmarkResult {
        crown_coarse_mm: r1.crown_disp_mm,
        crown_medium_mm: r2.crown_disp_mm,
        crown_fine_mm: r3.crown_disp_mm,
        convergence_pct: conv,
        cantilever_mm: cantilever, arch_ring_mpa: ring,
        fem_vm_mpa: r2.max_vm_mpa,
        equilibrium_error: r2.equilibrium_error,
        grade: if conv < 5.0 { 3.0 } else if conv < 12.0 { 2.0 }
            else { 1.0 },
    }
}
