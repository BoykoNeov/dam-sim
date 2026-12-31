//! Detailed 3D dam-wall model (v1.6.0).
//!
//! Parametric double-curvature arch / gravity / arch-gravity wall in a
//! V/U valley, meshed with 8-node hexahedra (angular x through-thickness
//! x vertical). Loads: hydrostatic face pressure, self-weight, seepage
//! pore-pressure field (structured-grid Laplace solve with drain line),
//! thermal eigenstrain, pseudo-static seismic inertia + Westergaard
//! added mass, ice line load, sediment pressure, creep-reduced modulus,
//! contraction-joint stiffness reduction and secant tensile damage
//! iterations. Foundation/abutment are distributed springs.
//!
//! Honest limits: linear-elastic hex8 with smeared secant damage (no
//! discrete cracks or joint contact), spring rock (no rock-mass mesh),
//! steady seepage, pseudo-static seismic. A detailed engineering
//! screening model, not a design-code dam-safety analysis.

/// Share of the free thermal strain applied (calibrated vs Hoover seasonal).
const THERMAL_FACTOR: f64 = 0.35;

use crate::reservoir::AddedMass;
use crate::sites::DamShape;
use crate::{principal_stresses, DamType, Params};

#[derive(Clone, Debug)]
pub struct Wall3dParams {
    pub density: usize,        // 1 coarse, 2 medium, 3 fine
    pub water_frac: f64,       // reservoir level / height
    pub seismic_g: f64,        // pseudo-static coefficient
    pub thermal_delta_c: f64,  // downstream-upstream temperature diff
    pub ice_kn_m: f64,         // ice line load
    pub sediment_m: f64,       // sediment depth against upstream face
    pub creep_factor: f64,     // 0..1, effective modulus reduction
    pub joint_factor: f64,     // 0..1 contraction-joint stiffness kept
    pub damage_on: bool,
    pub seepage_on: bool,
    pub valley_exp: f64,       // valley profile exponent
    pub double_curv: f64,      // 0..1 vertical curvature strength
    pub rock_ratio: f64,       // rock/concrete modulus ratio
    pub youngs_gpa: f64,
    pub rock_on: bool,         // meshed foundation + abutment rock
    pub fault_on: bool,
    pub fault_dip_deg: f64,    // fault plane dip from horizontal
    pub fault_offset: f64,     // plane offset, fraction of height
    pub fault_factor: f64,     // stiffness kept in fault band
    pub dyn_on: bool,          // modal time-history seismic
    pub pga_g: f64,
    pub dyn_duration_s: f64,
    pub damping_ratio: f64,
    pub dyn_seed: u64,
    pub solver_pc: usize,      // 0 Jacobi, 1 block, 2 block+deflation
    pub graded_mesh: bool,     // vertical grading toward base
    /// A real dam instead of the generic shape; water and own weight only.
    pub site: Option<&'static DamShape>,
    /// With `site`: rock as a half disc one dam height deep around the contact
    /// line, instead of the narrow columns of the generic wall.
    pub rock_body: bool,
}
impl Default for Wall3dParams {
    fn default() -> Self {
        Wall3dParams {
            density: 2, water_frac: 0.95, seismic_g: 0.0,
            thermal_delta_c: 8.0, ice_kn_m: 0.0, sediment_m: 8.0,
            creep_factor: 0.25, joint_factor: 0.55, damage_on: true,
            seepage_on: true, valley_exp: 2.2, double_curv: 0.6,
            rock_ratio: 0.35, youngs_gpa: 30.0,
            rock_on: true, fault_on: true, fault_dip_deg: 55.0,
            fault_offset: 0.15, fault_factor: 0.12,
            dyn_on: false, pga_g: 0.25, dyn_duration_s: 20.0,
            damping_ratio: 0.05, dyn_seed: 20261230, solver_pc: 3, graded_mesh: false,
            site: None, rock_body: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Wall3dResult {
    pub na: usize, pub nt: usize, pub nz: usize,
    pub nodes: usize, pub elements: usize,
    pub max_disp_mm: f64, pub crown_disp_mm: f64,
    pub max_vm_mpa: f64, pub max_tensile_mpa: f64,
    pub max_compressive_mpa: f64,
    pub cracked_frac: f64, pub max_damage: f64,
    pub arch_share: f64, pub abutment_mn: f64, pub foundation_mn: f64,
    pub uplift_mn: f64, pub seepage_m3_day: f64,
    pub first_freq_hz: f64, pub cg_iterations: usize,
    pub equilibrium_error: f64, pub concrete_mm3: f64,
    pub heel_tension_mpa: f64, pub toe_compression_mpa: f64,
    pub joint_opening_mm: f64, pub safety_margin: f64,
    pub total_nodes: usize, pub rock_elements: usize,
    pub fault_elements: usize, pub fault_slip_mm: f64,
    pub rock_max_vm_mpa: f64,
    pub dyn_peak_crown_mm: f64, pub dyn_peak_vm_mpa: f64,
    pub dyn_amplification: f64, pub dyn_residual_damage: f64,
    pub modal_freqs_hz: [f64; 6],
    pub dyn_series: Vec<[f64; 4]>, // t, accel g, crown mm, base shear MN
    pub rock_elems: Vec<[usize; 8]>,
    // Per-node fields, node order (iz, it, ia) as generated.
    pub coords: Vec<[f64; 3]>,
    pub disp_mm: Vec<[f64; 3]>,
    pub von_mises: Vec<f64>,
    pub principal1: Vec<f64>,
    pub damage: Vec<f64>,
    pub pore_kpa: Vec<f64>,
    pub temp_c: Vec<f64>,
}

pub(crate) struct WallElem {
    pub nodes: [usize; 8], pub ke: Vec<f64>, pub vol: f64,
    pub joint_scale: f64, pub mat_scale: f64, pub rock: bool,
    pub fault: bool,
}

pub(crate) fn invert3(m: &[f64; 9]) -> [f64; 9] {
    let det = m[0] * (m[4]*m[8] - m[5]*m[7])
        - m[1] * (m[3]*m[8] - m[5]*m[6])
        + m[2] * (m[3]*m[7] - m[4]*m[6]);
    if det.abs() <= 1e-12 {
        let d = |v: f64| 1.0 / v.max(1.0);
        return [d(m[0]), 0.0, 0.0, 0.0, d(m[4]), 0.0, 0.0, 0.0, d(m[8])];
    }
    [(m[4]*m[8]-m[5]*m[7])/det, (m[2]*m[7]-m[1]*m[8])/det, (m[1]*m[5]-m[2]*m[4])/det,
     (m[5]*m[6]-m[3]*m[8])/det, (m[0]*m[8]-m[2]*m[6])/det, (m[2]*m[3]-m[0]*m[5])/det,
     (m[3]*m[7]-m[4]*m[6])/det, (m[1]*m[6]-m[0]*m[7])/det, (m[0]*m[4]-m[1]*m[3])/det]
}

/// Nodal block-sparse stiffness (3x3 blocks). The pattern is fixed by the
/// mesh; values are refilled when damage changes the element scales.
struct BlockMatrix { row: Vec<usize>, col: Vec<u32>, val: Vec<[f64; 9]>, slot: Vec<[u32; 64]> }
impl BlockMatrix {
    fn new(nodes: usize, elems: &[WallElem]) -> Self {
        let mut near: Vec<Vec<u32>> = (0..nodes).map(|n| vec![n as u32]).collect();
        for e in elems { for &a in &e.nodes { for &b in &e.nodes {
            if !near[a].contains(&(b as u32)) { near[a].push(b as u32); }
        }}}
        let mut row = vec![0usize; nodes + 1];
        let mut col = Vec::new();
        for (n, list) in near.iter_mut().enumerate() {
            list.sort_unstable();
            col.extend_from_slice(list);
            row[n + 1] = col.len();
        }
        let slot = elems.iter().map(|e| {
            let mut m = [0u32; 64];
            for a in 0..8 { for b in 0..8 {
                let n = e.nodes[a];
                let k = col[row[n]..row[n + 1]].binary_search(&(e.nodes[b] as u32)).unwrap();
                m[a * 8 + b] = (row[n] + k) as u32;
            }}
            m
        }).collect();
        let val = vec![[0.0; 9]; col.len()];
        BlockMatrix { row, col, val, slot }
    }
    fn fill(&mut self, elems: &[WallElem], damage: &[f64], spring: &[f64]) {
        for v in &mut self.val { *v = [0.0; 9]; }
        for (ei, e) in elems.iter().enumerate() {
            let scale = e.joint_scale * e.mat_scale * (1.0 - damage[ei]);
            for a in 0..8 { for b in 0..8 {
                let v = &mut self.val[self.slot[ei][a * 8 + b] as usize];
                for i in 0..3 { for j in 0..3 {
                    v[i * 3 + j] += scale * e.ke[(3 * a + i) * 24 + 3 * b + j];
                }}
            }}
        }
        for n in 0..self.row.len() - 1 {
            let k = self.diag(n);
            for i in 0..3 { self.val[k][i * 4] += spring[3 * n + i]; }
        }
    }
    fn diag(&self, n: usize) -> usize {
        self.row[n] + self.col[self.row[n]..self.row[n + 1]].binary_search(&(n as u32)).unwrap()
    }
    fn mul(&self, x: &[f64]) -> Vec<f64> {
        let mut y = vec![0.0f64; x.len()];
        for n in 0..self.row.len() - 1 {
            let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
            for k in self.row[n]..self.row[n + 1] {
                let j = 3 * self.col[k] as usize;
                let (v, x) = (&self.val[k], &x[j..j + 3]);
                a += v[0] * x[0] + v[1] * x[1] + v[2] * x[2];
                b += v[3] * x[0] + v[4] * x[1] + v[5] * x[2];
                c += v[6] * x[0] + v[7] * x[1] + v[8] * x[2];
            }
            y[3 * n] = a; y[3 * n + 1] = b; y[3 * n + 2] = c;
        }
        y
    }
}

/// Eigenvalues and column eigenvectors of a small symmetric matrix
/// (cyclic Jacobi).
pub fn symmetric_eigen(m: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = m.len();
    let mut a = m.to_vec();
    let mut v = vec![vec![0.0f64; n]; n];
    for i in 0..n { v[i][i] = 1.0; }
    let scale = a.iter().flatten().fold(0.0f64, |s, x| s.max(x.abs()));
    for _sweep in 0..40 {
        let mut off = 0.0f64;
        for p in 0..n { for q in p + 1..n {
            off = off.max(a[p][q].abs());
            if a[p][q].abs() <= 1e-15 * scale { continue; }
            // Column update p' = c·p − s·q zeroes a[p][q] for this t.
            let h = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let t = (if h >= 0.0 { 1.0 } else { -1.0 }) / (h.abs() + (h * h + 1.0).sqrt());
            let c = 1.0 / (t * t + 1.0).sqrt();
            let sn = t * c;
            for k in 0..n {
                let (x, y) = (a[k][p], a[k][q]);
                a[k][p] = c * x - sn * y; a[k][q] = sn * x + c * y;
            }
            for k in 0..n {
                let (x, y) = (a[p][k], a[q][k]);
                a[p][k] = c * x - sn * y; a[q][k] = sn * x + c * y;
            }
            for k in 0..n {
                let (x, y) = (v[k][p], v[k][q]);
                v[k][p] = c * x - sn * y; v[k][q] = sn * x + c * y;
            }
        }}
        if off <= 1e-13 * scale { break; }
    }
    ((0..n).map(|i| a[i][i]).collect(), v)
}

pub fn wall3d(p: &Params, w: &Wall3dParams) -> Wall3dResult {
    let density = w.density.clamp(1, 3);
    let (na, nt, nz) = match density {
        1 => (17, 4, 13),
        3 => (33, 6, 21),
        _ => (25, 5, 17),
    };
    let nodes = na * nt * nz;
    let height = w.site.map_or(p.height_m.max(5.0), |s| s.height());
    let gravity = p.dam_type == DamType::Gravity;
    let radius0 = if gravity { p.arch_radius_m.max(60.0) * 25.0 }
        else { p.arch_radius_m.max(40.0) };
    let angle = if gravity {
        (p.crest_len_m / radius0).min(0.5)
    } else { p.arch_angle_deg.to_radians().clamp(0.3, 2.7) };
    let node_id = |ia: usize, it: usize, iz: usize| (iz * nt + it) * na + ia;

    // --- Geometry: valley profile, thickness taper, double curvature.
    let mut coords = vec![[0.0f64; 3]; nodes];
    if let Some(site) = w.site {
        let crest = site.at(height);
        for ia in 0..na {
            let deg = -crest.left_deg + (crest.left_deg + crest.right_deg)
                * ia as f64 / (na - 1) as f64;
            // The last strip keeps some height so its elements are not flat.
            let z_base = site.rock_z(deg).min(height * 0.94);
            for iz in 0..nz {
                let z = z_base + iz as f64 / (nz - 1) as f64 * (height - z_base);
                let [up, down] = site.faces(deg, z);
                for it in 0..nt {
                    let f = it as f64 / (nt - 1) as f64;
                    coords[node_id(ia, it, iz)] = [up[0] + (down[0] - up[0]) * f,
                        up[1] + (down[1] - up[1]) * f, z];
                }
            }
        }
    } else { for ia in 0..na {
        let u = ia as f64 / (na - 1) as f64;          // 0..1 across valley
        let side = (2.0 * u - 1.0).abs();             // 0 crown, 1 abutment
        // Valley floor rises toward abutments.
        let z_base = (height * 0.82 * side.powf(w.valley_exp.clamp(0.8, 5.0))).min(height * 0.55);
        for iz in 0..nz {
            let zf_raw = iz as f64 / (nz - 1) as f64;
            let zf = if w.graded_mesh { zf_raw.powf(1.35) }
                else { zf_raw }; // graded: finer near base
            let z = z_base + zf * (height - z_base);
            let zfrac = z / height;
            let t_base = if gravity { p.base_width_m }
                else if p.dam_type == DamType::Arch {
                    (p.base_width_m * 0.38).max(p.crest_width_m * 1.4)
                } else { (p.base_width_m * 0.55).max(p.crest_width_m * 1.6) };
            let mut thick = p.crest_width_m
                + (t_base - p.crest_width_m) * (1.0 - zfrac).max(0.0).powf(1.35);
            thick *= 1.0 + 0.35 * side.powi(3);       // abutment thickening
            // Double curvature: radius shrinks toward crest, upstream
            // face leans downstream at crest (overhang).
            // Radius shrink capped in metres so near-straight
            // gravity walls do not lean hundreds of metres.
            let shrink = (0.28 * w.double_curv.clamp(0.0, 1.0)
                * radius0).min(height * 0.35);
            let radius = radius0 - shrink * zfrac;
            let lean = w.double_curv.clamp(0.0, 1.0) * height * 0.045 * zfrac * zfrac;
            let theta = -angle / 2.0 + angle * u;
            for it in 0..nt {
                let tf = it as f64 / (nt - 1) as f64; // 0 upstream
                let r = radius - tf * thick + lean;
                coords[node_id(ia, it, iz)] = [
                    r * theta.sin(),
                    radius0 - r * theta.cos(),
                    z,
                ];
            }
        }
    }}

    let fan = w.site.is_some() && w.rock_on && w.rock_body;
    // --- Rock mass nodes: foundation layers below base + abutment
    // blocks beyond both ends (shared interface nodes with wall).
    let wall_nodes = nodes;
    let rock_layers = 3usize;
    let mut fond_id = vec![vec![vec![0usize; rock_layers]; nt]; na];
    let mut abut_id = vec![vec![vec![vec![0usize; rock_layers]; nz]; nt]; 2];
    if w.rock_on {
        let depths = [0.20, 0.50, 0.95];
        if fan { for ia in 0..na {
            // Rock as a half disc of one dam height around the contact line,
            // square to it, the way the published models have it.
            let mid = |ia: usize| [0, 1, 2].map(|k| 0.5 * (coords[node_id(ia, 0, 0)][k]
                + coords[node_id(ia, nt - 1, 0)][k]));
            let (a, b, c) = (mid(ia.max(1) - 1), mid((ia + 1).min(na - 1)), mid(ia));
            let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
            let len = dx.hypot(dz);
            let out = [dz / len, -dx / len];
            for it in 0..nt {
                let base = coords[node_id(ia, it, 0)];
                let (sin, cos) = (std::f64::consts::PI * it as f64 / (nt - 1) as f64).sin_cos();
                let edge = [c[0] + height * sin * out[0], c[1] - height * cos,
                    c[2] + height * sin * out[1]];
                for (l, f) in [0.12, 0.4, 1.0].into_iter().enumerate() {
                    fond_id[ia][it][l] = coords.len();
                    coords.push([0, 1, 2].map(|k| base[k] + (edge[k] - base[k]) * f));
                }
            }
        }} else { for ia in 0..na { for it in 0..nt {
            let base = coords[node_id(ia, it, 0)];
            for l in 0..rock_layers {
                fond_id[ia][it][l] = coords.len();
                coords.push([base[0] * (1.0 + 0.12 * (l + 1) as f64),
                             base[1], base[2] - depths[l] * height]);
            }
        }}}
        let offsets = [0.18, 0.45, 0.85];
        if !fan { for side in 0..2 {
            let ia_end = if side == 0 { 0 } else { na - 1 };
            let sign = if side == 0 { -1.0 } else { 1.0 };
            for it in 0..nt { for iz in 0..nz {
                let base = coords[node_id(ia_end, it, iz)];
                for l in 0..rock_layers {
                    abut_id[side][it][iz][l] = coords.len();
                    coords.push([base[0] + sign * offsets[l] * height * 0.9,
                                 base[1], base[2]]);
                }
            }}
        }}
    }
    let total_nodes = coords.len();
    let dof_total = total_nodes * 3;

    // --- Seepage: Laplace head field on structured grid.
    let water_z = w.water_frac.clamp(0.0, 1.05) * height;
    let tail_z = p.tailwater_m.clamp(0.0, height * 0.5);
    let mut head = vec![0.0f64; nodes];
    for iz in 0..nz { for it in 0..nt { for ia in 0..na {
        let id = node_id(ia, it, iz);
        let z = coords[id][2];
        head[id] = if it == 0 { water_z.max(z) }
            else if it == nt - 1 { tail_z.max(z) }
            else { z + (water_z - z).max(0.0) * (1.0 - it as f64 / (nt - 1) as f64) };
    }}}
    if w.seepage_on {
        // Drain line at it=1 near base: head pulled toward tailwater.
        let drain = p.drain_effectiveness.clamp(0.0, 0.95);
        for _ in 0..220 {
            let old = head.clone();
            for iz in 0..nz { for it in 1..nt - 1 { for ia in 0..na {
                let id = node_id(ia, it, iz);
                let z = coords[id][2];
                let mut sum = 0.0; let mut cnt = 0.0;
                for (ja, jt, jz) in [
                    (ia.wrapping_sub(1), it, iz), (ia + 1, it, iz),
                    (ia, it - 1, iz), (ia, it + 1, iz),
                    (ia, it, iz.wrapping_sub(1)), (ia, it, iz + 1),
                ] {
                    if ja < na && jt < nt && jz < nz {
                        sum += old[node_id(ja, jt, jz)]; cnt += 1.0;
                    }
                }
                let mut h = sum / cnt;
                if it == 1 && iz <= nz / 4 {
                    h = h * (1.0 - drain) + tail_z.max(z) * drain;
                }
                head[id] = h.max(z - 2.0);
            }}}
        }
    }
    let mut pore_kpa: Vec<f64> = (0..nodes).map(|i| {
        (head[i] - coords[i][2]).max(0.0) * 9.81
    }).collect();
    for i in nodes..total_nodes {
        pore_kpa.push((water_z - coords[i][2]).max(0.0) * 9.81 * 0.55);
    }
    if w.site.is_some() { pore_kpa.fill(0.0); }

    // --- Temperature field: seasonal through-thickness profile.
    let mut temp_c: Vec<f64> = (0..nodes).map(|i| {
        let iz = i / (nt * na); let it = (i / na) % nt;
        let tf = it as f64 / (nt - 1) as f64;
        let zf = iz as f64 / (nz - 1) as f64;
        11.0 + w.thermal_delta_c * (tf - 0.35) * (0.55 + 0.45 * zf)
    }).collect();
    temp_c.resize(total_nodes, 11.0);

    // --- Element stiffness assembly (stored per element for damage).
    let e_mod = w.youngs_gpa.max(1.0) * 1e9
        * (1.0 - 0.55 * w.creep_factor.clamp(0.0, 1.0));
    let nu = 0.2f64;
    let lambda = e_mod * nu / ((1.0 + nu) * (1.0 - 2.0 * nu));
    let mu = e_mod / (2.0 * (1.0 + nu));
    let mut dmat = [[0.0f64; 6]; 6];
    for i in 0..3 {
        for j in 0..3 { dmat[i][j] = lambda; }
        dmat[i][i] = lambda + 2.0 * mu;
    }
    for i in 3..6 { dmat[i][i] = mu; }

    let corner_offsets = [
        (0,0,0),(1,0,0),(1,1,0),(0,1,0),
        (0,0,1),(1,0,1),(1,1,1),(0,1,1),
    ];
    let corner_signs = [
        (-1.,-1.,-1.),(1.,-1.,-1.),(1.,1.,-1.),(-1.,1.,-1.),
        (-1.,-1.,1.),(1.,-1.,1.),(1.,1.,1.),(-1.,1.,1.),
    ];
    let gauss = [-0.5773502691896258f64, 0.5773502691896258];

    struct Spec { nodes: [usize; 8], joint_scale: f64,
                  mat_scale: f64, rock: bool, fault: bool }
    let mut specs: Vec<Spec> = Vec::new();
    let joint_every = ((na - 1) / 6).max(2);
    for iz in 0..nz - 1 { for it in 0..nt - 1 { for ia in 0..na - 1 {
        let mut en = [0usize; 8];
        for (c, &(da, dt, dz)) in corner_offsets.iter().enumerate() {
            en[c] = node_id(ia + da, it + dt, iz + dz);
        }
        let joint_scale = if ia % joint_every == joint_every - 1 {
            0.25 + 0.75 * w.joint_factor.clamp(0.0, 1.0)
        } else { 1.0 };
        specs.push(Spec { nodes: en, joint_scale, mat_scale: 1.0,
                          rock: false, fault: false });
    }}}
    if w.rock_on {
        let rock_scale = w.rock_ratio.clamp(0.02, 2.0);
        let dip = w.fault_dip_deg.clamp(5.0, 89.0).to_radians();
        let fault_spec = |en: [usize; 8], specs: &mut Vec<Spec>| {
            let cen = [0, 1, 2].map(|k|
                en.iter().map(|&n| coords[n][k]).sum::<f64>() / 8.0);
            // Fault plane: sin(dip)*x + cos(dip)*z = offset*height.
            let dist = (dip.sin() * cen[0] + dip.cos() * cen[2]
                - w.fault_offset * height).abs();
            let fault = w.fault_on && dist < 0.07 * height;
            let mat_scale = rock_scale * if fault {
                w.fault_factor.clamp(0.01, 1.0)
            } else { 1.0 };
            specs.push(Spec { nodes: en, joint_scale: 1.0,
                              mat_scale, rock: true, fault });
        };
        // Foundation elements.
        for l in 0..rock_layers {
            for ia in 0..na - 1 { for it in 0..nt - 1 {
                let top = |ia: usize, it: usize| if l == 0 {
                    node_id(ia, it, 0)
                } else { fond_id[ia][it][l - 1] };
                let bot = |ia: usize, it: usize| fond_id[ia][it][l];
                let en = [bot(ia,it), bot(ia+1,it), bot(ia+1,it+1),
                          bot(ia,it+1), top(ia,it), top(ia+1,it),
                          top(ia+1,it+1), top(ia,it+1)];
                fault_spec(en, &mut specs);
            }}
        }
        // Abutment elements.
        for side in 0..if fan { 0 } else { 2 } {
            let ia_end = if side == 0 { 0 } else { na - 1 };
            for l in 0..rock_layers {
                for it in 0..nt - 1 { for iz in 0..nz - 1 {
                    let inner = |it: usize, iz: usize| if l == 0 {
                        node_id(ia_end, it, iz)
                    } else { abut_id[side][it][iz][l - 1] };
                    let outer = |it: usize, iz: usize|
                        abut_id[side][it][iz][l];
                    let en = [inner(it,iz), outer(it,iz),
                              outer(it+1,iz), inner(it+1,iz),
                              inner(it,iz+1), outer(it,iz+1),
                              outer(it+1,iz+1), inner(it+1,iz+1)];
                    fault_spec(en, &mut specs);
                }}
            }
        }
    }
    let mut elems: Vec<WallElem> = Vec::new();
    let mut force = vec![0.0f64; dof_total];
    let rho_c = p.concrete_density.max(1000.0);
    let alpha_t = 1.0e-5f64;
    // Mean over the wall only; the rock is held at its own reference.
    let temp_mean = temp_c[..nodes].iter().sum::<f64>() / nodes as f64;

    let mut thermal_force: Vec<[f64; 24]> = Vec::with_capacity(specs.len());
    for spec in &specs {
        let en = spec.nodes;
        let mut ke = vec![0.0f64; 24 * 24];
        let mut volume = 0.0;
        let mut f_body = [0.0f64; 24];
        let mut f_thermal = [0.0f64; 24];
        for &gx in &gauss { for &gy in &gauss { for &gz in &gauss {
            let mut dn_dxi = [[0.0f64; 3]; 8];
            let mut shape = [0.0f64; 8];
            for c in 0..8 {
                let (sx, sy, sz) = corner_signs[c];
                shape[c] = 0.125 * (1.0 + sx * gx) * (1.0 + sy * gy) * (1.0 + sz * gz);
                dn_dxi[c][0] = 0.125 * sx * (1.0 + sy * gy) * (1.0 + sz * gz);
                dn_dxi[c][1] = 0.125 * sy * (1.0 + sx * gx) * (1.0 + sz * gz);
                dn_dxi[c][2] = 0.125 * sz * (1.0 + sx * gx) * (1.0 + sy * gy);
            }
            let mut jac = [[0.0f64; 3]; 3];
            for c in 0..8 { for i in 0..3 { for j in 0..3 {
                jac[i][j] += dn_dxi[c][j] * coords[en[c]][i];
            }}}
            let det = jac[0][0] * (jac[1][1] * jac[2][2] - jac[1][2] * jac[2][1])
                - jac[0][1] * (jac[1][0] * jac[2][2] - jac[1][2] * jac[2][0])
                + jac[0][2] * (jac[1][0] * jac[2][1] - jac[1][1] * jac[2][0]);
            if det.abs() < 1e-9 { continue; }
            let inv = [
                [(jac[1][1]*jac[2][2]-jac[1][2]*jac[2][1])/det,
                 (jac[0][2]*jac[2][1]-jac[0][1]*jac[2][2])/det,
                 (jac[0][1]*jac[1][2]-jac[0][2]*jac[1][1])/det],
                [(jac[1][2]*jac[2][0]-jac[1][0]*jac[2][2])/det,
                 (jac[0][0]*jac[2][2]-jac[0][2]*jac[2][0])/det,
                 (jac[0][2]*jac[1][0]-jac[0][0]*jac[1][2])/det],
                [(jac[1][0]*jac[2][1]-jac[1][1]*jac[2][0])/det,
                 (jac[0][1]*jac[2][0]-jac[0][0]*jac[2][1])/det,
                 (jac[0][0]*jac[1][1]-jac[0][1]*jac[1][0])/det],
            ];
            // B matrix 6 x 24
            let mut b = [[0.0f64; 24]; 6];
            for c in 0..8 {
                let mut dn = [0.0f64; 3];
                for i in 0..3 { for j in 0..3 {
                    dn[i] += inv[j][i] * dn_dxi[c][j];
                }}
                b[0][3*c] = dn[0]; b[1][3*c+1] = dn[1]; b[2][3*c+2] = dn[2];
                b[3][3*c] = dn[1]; b[3][3*c+1] = dn[0];
                b[4][3*c+1] = dn[2]; b[4][3*c+2] = dn[1];
                b[5][3*c] = dn[2]; b[5][3*c+2] = dn[0];
            }
            let wdet = det.abs();
            volume += wdet;
            // ke += B^T D B detJ
            let mut db = [[0.0f64; 24]; 6];
            for i in 0..6 { for j in 0..24 {
                db[i][j] = (0..6).map(|k| dmat[i][k] * b[k][j]).sum();
            }}
            for i in 0..24 { for j in 0..24 {
                ke[i * 24 + j] += wdet * (0..6).map(|k| b[k][i] * db[k][j]).sum::<f64>();
            }}
            // Body forces: gravity, seismic inertia (downstream +y),
            // pore-pressure gradient, thermal eigenstrain.
            let t_gp: f64 = (0..8).map(|c| shape[c] * temp_c[en[c]]).sum();
            let eps_th = if spec.rock { 0.0 }
                else { alpha_t * (t_gp - temp_mean) * THERMAL_FACTOR }; // calibrated vs Hoover seasonal
            let sig_th = [
                (dmat[0][0] + dmat[0][1] + dmat[0][2]) * eps_th,
                (dmat[1][0] + dmat[1][1] + dmat[1][2]) * eps_th,
                (dmat[2][0] + dmat[2][1] + dmat[2][2]) * eps_th,
                0.0, 0.0, 0.0,
            ];
            // Pore gradient approx from nodal pore pressures.
            let mut grad_p = [0.0f64; 3];
            for c in 0..8 {
                let mut dn = [0.0f64; 3];
                for i in 0..3 { for j in 0..3 {
                    dn[i] += inv[j][i] * dn_dxi[c][j];
                }}
                for i in 0..3 { grad_p[i] += dn[i] * pore_kpa[en[c]] * 1000.0; }
            }
            let rho_e = if spec.rock { 2600.0 } else { rho_c };
            // Massless foundation: ground motion is applied at the dam, so
            // rock contributes stiffness but no inertia force.
            let rho_seismic = if spec.rock { 0.0 } else { rho_c };
            let pore_fac = if spec.rock { 0.12 } else { 0.35 };
            for c in 0..8 {
                let n = shape[c] * wdet;
                f_body[3*c]   += -grad_p[0] * n * pore_fac;
                f_body[3*c+1] += (rho_seismic * 9.81 * w.seismic_g.max(0.0)
                    - grad_p[1] * pore_fac) * n;
                // Rock self-weight is largely in-situ equilibrated.
                let grav_fac = if !spec.rock { 1.0 }
                    else if w.site.is_some() { 0.0 } else { 0.30 };
                f_body[3*c+2] += (-rho_e * 9.81 * grav_fac
                    - grad_p[2] * pore_fac) * n;
            }
            for i in 0..24 {
                f_thermal[i] += wdet * (0..6).map(|k| b[k][i] * sig_th[k]).sum::<f64>();
            }
        }}}
        for c in 0..8 { for k in 0..3 {
            force[3 * en[c] + k] += f_body[3 * c + k];
        }}
        thermal_force.push(f_thermal);
        elems.push(WallElem { nodes: en, ke, vol: volume,
            joint_scale: spec.joint_scale, mat_scale: spec.mat_scale,
            rock: spec.rock, fault: spec.fault });
    }
    let concrete_mm3: f64 = elems.iter().filter(|e| !e.rock)
        .map(|e| e.vol).sum::<f64>() / 1.0e6;
    let rock_elems: Vec<[usize; 8]> = elems.iter().filter(|e| e.rock)
        .map(|e| e.nodes).collect();
    let fault_elements = elems.iter().filter(|e| e.fault).count();

    // --- Face loads: hydrostatic + Westergaard + sediment + ice.
    let mut uplift_mn = 0.0;
    for iz in 0..nz - 1 { for ia in 0..na - 1 {
        // Upstream quad (it=0)
        let quad = [node_id(ia, 0, iz), node_id(ia + 1, 0, iz),
                    node_id(ia + 1, 0, iz + 1), node_id(ia, 0, iz + 1)];
        let cen = [0, 1, 2].map(|k| quad.iter().map(|&n| coords[n][k]).sum::<f64>() / 4.0);
        // Quad area via two triangles, normal pointing upstream (-y-ish).
        let tri_area = |a: [f64;3], b: [f64;3], c: [f64;3]| -> ([f64;3], f64) {
            let u = [b[0]-a[0], b[1]-a[1], b[2]-a[2]];
            let v = [c[0]-a[0], c[1]-a[1], c[2]-a[2]];
            let cr = [u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]];
            let m = (cr[0]*cr[0] + cr[1]*cr[1] + cr[2]*cr[2]).sqrt();
            if m < 1e-9 { ([0.0, -1.0, 0.0], 0.0) }
            else { ([cr[0]/m, cr[1]/m, cr[2]/m], m / 2.0) }
        };
        let (n1, a1) = tri_area(coords[quad[0]], coords[quad[1]], coords[quad[2]]);
        let (n2, a2) = tri_area(coords[quad[0]], coords[quad[2]], coords[quad[3]]);
        let area = a1 + a2;
        let mut normal = [0, 1, 2].map(|k| (n1[k] * a1 + n2[k] * a2) / area.max(1e-9));
        if normal[1] > 0.0 { normal = [-normal[0], -normal[1], -normal[2]]; }
        let depth = (water_z - cen[2]).max(0.0);
        let mut pressure = 9810.0 * depth;
        // Westergaard added mass pressure (pseudo-static seismic).
        pressure += 0.875 * w.seismic_g.max(0.0) * 9810.0
            * (depth * water_z.max(1.0)).sqrt();
        // Sediment: equivalent fluid 1.3 t/m3 lateral coefficient 0.4.
        let sed_depth = (w.sediment_m.max(0.0) - cen[2]).max(0.0);
        pressure += 0.4 * 1300.0 * 9.81 * sed_depth;
        let f = pressure * area / 4.0;
        for &n in &quad { for k in 0..3 {
            force[3 * n + k] += -normal[k] * f;
        }}
        // Ice line load at surface row.
        if iz == nz - 2 && w.ice_kn_m > 0.0 {
            let seg = ((coords[quad[1]][0] - coords[quad[0]][0]).powi(2)
                + (coords[quad[1]][1] - coords[quad[0]][1]).powi(2)).sqrt();
            for &n in &[quad[2], quad[3]] {
                force[3 * n + 1] += w.ice_kn_m * 1000.0 * seg / 2.0;
            }
        }
    }}
    // Uplift on base nodes from pore field.
    for ia in 0..na - 1 { for it in 0..nt - 1 {
        let q = [node_id(ia, it, 0), node_id(ia + 1, it, 0),
                 node_id(ia + 1, it + 1, 0), node_id(ia, it + 1, 0)];
        // Plan area (shoelace) of the base quad.
        let area = 0.5 * (0..4).map(|k| {
            let (a, b) = (coords[q[k]], coords[q[(k + 1) % 4]]);
            a[0] * b[1] - b[0] * a[1]
        }).sum::<f64>().abs();
        uplift_mn += q.iter().map(|&n| pore_kpa[n]).sum::<f64>() / 4.0 * area / 1.0e3;
    }}

    // --- Springs: foundation (iz=0) and abutments (ia ends).
    let k_spring = e_mod * w.rock_ratio.clamp(0.02, 2.0) * 0.9;
    let mut spring = vec![0.0f64; dof_total];
    for ia in 0..na { for it in 0..nt {
        let id = node_id(ia, it, 0);
        let trib = (p.crest_len_m / na as f64) * (p.base_width_m / nt as f64);
        for k in 0..3 { spring[3 * id + k] += k_spring * trib / height * 0.5; }
    }}
    for iz in 0..nz { for it in 0..nt { for &ia in &[0usize, na - 1] {
        let id = node_id(ia, it, iz);
        let trib = (height / nz as f64) * (p.base_width_m / nt as f64);
        for k in 0..3 { spring[3 * id + k] += k_spring * trib / height * 0.8; }
    }}}
    if fan { spring.fill(0.0); }
    if w.rock_on {
        // Far-field boundary springs on rock exterior.
        for ia in 0..na { for it in 0..nt {
            let id = fond_id[ia][it][rock_layers - 1];
            for k in 0..3 { spring[3 * id + k] += k_spring * if fan { 1e4 } else { 2.2 }; }
        }}
        for side in 0..if fan { 0 } else { 2 } { for it in 0..nt { for iz in 0..nz {
            let id = abut_id[side][it][iz][rock_layers - 1];
            for k in 0..3 { spring[3 * id + k] += k_spring * 2.2; }
        }}}
    }

    // --- Solve with secant damage iterations.
    let ft = (p.concrete_strength_mpa.max(5.0) * 0.11).max(1.2) * 1e6;
    let mut elem_damage = vec![0.0f64; elems.len()];
    let mut disp = vec![0.0f64; dof_total];
    let mut cg_total = 0usize;
    let iterations = if w.damage_on { 3 } else { 1 };
    let mut stiffness = BlockMatrix::new(total_nodes, &elems);
    let mechanical = force;
    let mut force = mechanical.clone();
    for _round in 0..iterations {
        stiffness.fill(&elems, &elem_damage, &spring);
        // Thermal load follows the current (joint- and damage-reduced) modulus.
        force.copy_from_slice(&mechanical);
        for (ei, e) in elems.iter().enumerate() {
            if e.rock { continue; }
            let scale = e.joint_scale * e.mat_scale * (1.0 - elem_damage[ei]);
            for c in 0..8 { for k in 0..3 {
                force[3 * e.nodes[c] + k] += scale * thermal_force[ei][3 * c + k];
            }}
        }
        // Jacobi preconditioner from diagonal.
        let mut diag = vec![0.0f64; dof_total];
        for n in 0..total_nodes {
            let v = stiffness.val[stiffness.diag(n)];
            for k in 0..3 { diag[3 * n + k] = v[k * 4]; }
        }
        // Block-Jacobi: inverse 3x3 nodal diagonal blocks.
        let mut block_inv = vec![[0.0f64; 9]; total_nodes];
        if w.solver_pc >= 1 {
            for n in 0..total_nodes {
                let m = stiffness.val[stiffness.diag(n)];
                block_inv[n] = invert3(&m);
            }
        }
        let apply_pc = |r: &[f64]| -> Vec<f64> {
            if w.solver_pc >= 1 {
                let mut z = vec![0.0f64; dof_total];
                for n in 0..total_nodes {
                    let m = block_inv[n];
                    for a in 0..3 {
                        z[3*n+a] = m[a*3] * r[3*n]
                            + m[a*3+1] * r[3*n+1]
                            + m[a*3+2] * r[3*n+2];
                    }
                }
                z
            } else {
                (0..dof_total).map(|i| r[i] / diag[i].max(1.0)).collect()
            }
        };
        let matvec = |x: &[f64]| stiffness.mul(x);
        // Deflation coarse correction (pc=2): 6 near-null modes
        // (translations + height-weighted), E = Z^T A Z inverted.
        let mut defl_z: Vec<Vec<f64>> = Vec::new();
        let mut defl_einv: Vec<Vec<f64>> = Vec::new();
        if w.solver_pc >= 2 {
            let n_modes = if w.solver_pc == 3 { 24 } else { 6 };
            for mode in 0..n_modes {
                let mut z = vec![0.0f64; dof_total];
                for n in 0..total_nodes {
                    // pc=3 aggregates: 8 regions (x sign, z band)
                    // x 3 axes; pc=2: global + height-weighted.
                    let include = if w.solver_pc == 3 {
                        let region = (mode / 3) as i32;
                        let xreg = if coords[n][0] >= 0.0 { 1 } else { 0 };
                        let zband = ((coords[n][2] / height.max(1.0))
                            * 4.0).floor().min(3.0) as i32;
                        xreg + 2 * zband == region
                    } else { true };
                    if include {
                        let wgt = if w.solver_pc == 3 || mode < 3 {
                            1.0
                        } else {
                            coords[n][2] / height.max(1.0)
                        };
                        z[3 * n + (mode % 3)] = wgt
                            / (total_nodes as f64).sqrt();
                    }
                }
                defl_z.push(z);
            }
            let az: Vec<Vec<f64>> = defl_z.iter()
                .map(|z| matvec(z)).collect();
            let nm = defl_z.len();
            let mut e = vec![vec![0.0f64; 2 * nm]; nm];
            for a in 0..nm {
                for b in 0..nm {
                    e[a][b] = defl_z[a].iter().zip(&az[b])
                        .map(|(x, y)| x * y).sum();
                }
                e[a][nm + a] = 1.0;
            }
            for col in 0..nm {
                let piv = (col..nm).max_by(|&a, &b|
                    e[a][col].abs().partial_cmp(&e[b][col].abs())
                        .unwrap()).unwrap();
                e.swap(col, piv);
                let d = e[col][col];
                if d.abs() < 1e-18 { continue; }
                for j in 0..2 * nm { e[col][j] /= d; }
                for row in 0..nm {
                    if row != col {
                        let f = e[row][col];
                        for j in 0..2 * nm {
                            let v = e[col][j];
                            e[row][j] -= f * v;
                        }
                    }
                }
            }
            defl_einv = e.iter().map(|row| row[nm..].to_vec()).collect();
        }
        let apply_full = |r: &[f64]| -> Vec<f64> {
            let mut z = apply_pc(r);
            if w.solver_pc >= 2 && !defl_einv.is_empty() {
                let nm = defl_z.len();
                let mut zr = vec![0.0f64; nm];
                for a in 0..nm {
                    zr[a] = defl_z[a].iter().zip(r)
                        .map(|(x, y)| x * y).sum();
                }
                for a in 0..nm {
                    let coef: f64 = (0..nm)
                        .map(|b| defl_einv[a][b] * zr[b]).sum();
                    for i in 0..dof_total {
                        z[i] += coef * defl_z[a][i];
                    }
                }
            }
            z
        };
        // Preconditioned CG, warm-started.
        let mut x = disp.clone();
        let ax = matvec(&x);
        let mut r: Vec<f64> = (0..dof_total).map(|i| force[i] - ax[i]).collect();
        let mut z: Vec<f64> = apply_full(&r);
        let mut dir = z.clone();
        let mut rz: f64 = r.iter().zip(&z).map(|(a, b)| a * b).sum();
        let f_norm = force.iter().map(|v| v * v).sum::<f64>().sqrt().max(1.0);
        let mut cg = 0usize;
        for _ in 0..900 {
            cg += 1;
            let ad = matvec(&dir);
            let dad: f64 = dir.iter().zip(&ad).map(|(a, b)| a * b).sum();
            if dad.abs() < 1e-12 { break; }
            let step = rz / dad;
            for i in 0..dof_total { x[i] += step * dir[i]; r[i] -= step * ad[i]; }
            let r_norm = r.iter().map(|v| v * v).sum::<f64>().sqrt();
            if r_norm / f_norm < 1e-7 { break; }
            z = apply_full(&r);
            let rz_new: f64 = r.iter().zip(&z).map(|(a, b)| a * b).sum();
            let beta = rz_new / rz.max(1e-30);
            for i in 0..dof_total { dir[i] = z[i] + beta * dir[i]; }
            rz = rz_new;
        }
        cg_total += cg;
        disp = x;
        if w.damage_on {
            // Element centroid stress -> tensile damage update.
            for (ei, e) in elems.iter().enumerate() {
                if e.rock { continue; }
                let s = wall_stress(e, &coords, &disp, &dmat, &temp_c, temp_mean)
                    .map(|v| v * e.joint_scale);
                let (p1, _) = principal_stresses(&s);
                if p1 > ft {
                    let target = (1.0 - ft / p1).clamp(0.0, 0.92);
                    elem_damage[ei] = elem_damage[ei].max(target);
                }
            }
        }
    }

    // --- Nodal stress recovery (element centroid averaged to nodes).
    let mut vm_sum = vec![0.0f64; total_nodes];
    let mut p3_sum = vec![0.0f64; total_nodes];
    let mut p1_sum = vec![0.0f64; total_nodes];
    let mut dmg_sum = vec![0.0f64; total_nodes];
    let mut cnt = vec![0.0f64; total_nodes];
    let mut max_vm = 0.0f64; let mut max_ten = 0.0f64;
    let mut max_comp = 0.0f64; let mut rock_max_vm = 0.0f64;
    let mut fault_shear_mpa = 0.0f64;
    for (ei, e) in elems.iter().enumerate() {
        // Stress actually carried: joints, rock ratio and damage all reduce it.
        let carried = e.joint_scale * e.mat_scale * (1.0 - elem_damage[ei]);
        let s = wall_stress(e, &coords, &disp, &dmat, &temp_c, temp_mean)
            .map(|v| v * carried);
        let vm = (0.5 * ((s[0]-s[1]).powi(2) + (s[1]-s[2]).powi(2)
            + (s[2]-s[0]).powi(2))
            + 3.0 * (s[3].powi(2) + s[4].powi(2) + s[5].powi(2))).sqrt() / 1e6;
        let (p1, p3) = principal_stresses(&s);
        if e.rock {
            rock_max_vm = rock_max_vm.max(vm);
            if e.fault {
                fault_shear_mpa = fault_shear_mpa
                    .max((s[3].powi(2) + s[4].powi(2)).sqrt() / 1e6);
            }
        } else {
            max_vm = max_vm.max(vm);
            max_ten = max_ten.max(p1 / 1e6);
            max_comp = max_comp.max(-p3 / 1e6);
        }
        for &n in &e.nodes {
            vm_sum[n] += vm; p1_sum[n] += p1 / 1e6;
            p3_sum[n] += p3 / 1e6;
            dmg_sum[n] += elem_damage[ei]; cnt[n] += 1.0;
        }
    }
    let von_mises: Vec<f64> = (0..total_nodes).map(|i| vm_sum[i] / cnt[i].max(1.0)).collect();
    let principal1: Vec<f64> = (0..total_nodes).map(|i| p1_sum[i] / cnt[i].max(1.0)).collect();
    let damage: Vec<f64> = (0..total_nodes).map(|i| dmg_sum[i] / cnt[i].max(1.0)).collect();
    let disp_mm: Vec<[f64; 3]> = (0..total_nodes).map(|i| [
        disp[3*i] * 1000.0, disp[3*i+1] * 1000.0, disp[3*i+2] * 1000.0,
    ]).collect();
    let max_disp_mm = disp_mm.iter()
        .map(|d| (d[0]*d[0] + d[1]*d[1] + d[2]*d[2]).sqrt())
        .fold(0.0, f64::max);
    let crown = node_id(na / 2, nt - 1, nz - 1);
    let crown_disp_mm = disp_mm[crown][1];
    let concrete_elems = elems.iter().filter(|e| !e.rock).count().max(1);
    let cracked_frac = elems.iter().zip(&elem_damage)
        .filter(|(e, &d)| !e.rock && d > 0.05).count() as f64
        / concrete_elems as f64;
    let max_damage = elem_damage.iter().cloned().fold(0.0, f64::max);

    // Reactions: abutment vs foundation spring forces (downstream).
    let mut abutment_mn = 0.0; let mut foundation_mn = 0.0;
    for ia in 0..na { for it in 0..nt {
        let id = node_id(ia, it, 0);
        foundation_mn += spring[3*id+1] * disp[3*id+1] / 1e6;
    }}
    for iz in 0..nz { for it in 0..nt { for &ia in &[0usize, na - 1] {
        let id = node_id(ia, it, iz);
        // Arch thrust arrives at abutments largely laterally.
        abutment_mn += (spring[3*id] * disp[3*id]).abs() / 1e6
            + (spring[3*id+1] * disp[3*id+1]).abs() / 1e6;
    }}}
    let arch_share = if abutment_mn.abs() + foundation_mn.abs() > 1e-9 {
        abutment_mn.abs() / (abutment_mn.abs() + foundation_mn.abs())
    } else { 0.0 };

    // Equilibrium: total applied downstream force vs spring reaction.
    let applied_y: f64 = (0..total_nodes).map(|i| force[3*i+1]).sum();
    let reacted_y: f64 = (0..total_nodes).map(|i| spring[3*i+1] * disp[3*i+1]).sum();
    let equilibrium_error = if applied_y.abs() > 1.0 {
        ((applied_y - reacted_y) / applied_y).abs()
    } else { 0.0 };

    // Lumped nodal mass from element volumes; the water moves with the
    // upstream face as an incompressible fluid.
    // Rock is massless: it adds compliance without spurious rock modes.
    let water = AddedMass::new(na, nz, water_z, |ia, iz| {
        let n = node_id(ia, 0, iz);
        (n, coords[n])
    });
    let mut node_mass = vec![0.0f64; total_nodes];
    for e in elems.iter().filter(|e| !e.rock) {
        for &n in &e.nodes { node_mass[n] += e.vol * rho_c / 8.0; }
    }
    // First frequency: Rayleigh quotient on static shape.
    let (mut num, mut den) = (0.0f64, 0.0f64);
    for i in 0..dof_total {
        num += mechanical[i] * disp[i];
        den += node_mass[i / 3] * disp[i] * disp[i];
    }
    let mut water_force = vec![0.0f64; dof_total];
    water.add(&disp, &mut water_force);
    den += disp.iter().zip(&water_force).map(|(d, f)| d * f).sum::<f64>();
    let first_freq_hz = if den > 0.0 && num > 0.0 {
        (num / den).sqrt() / (2.0 * std::f64::consts::PI)
    } else { 0.0 };

    // Seepage outflow estimate at downstream face (Darcy, k=1e-9 m/s).
    let grad = ((water_z - tail_z).max(0.0) / p.base_width_m.max(5.0)).max(0.0);
    let seepage_m3_day = 1e-9 * grad * (p.crest_len_m * height) * 86400.0;

    let heel = node_id(na / 2, 0, 0);
    let toe = node_id(na / 2, nt - 1, 0);
    // Joint opening: angular displacement jump across a joint column.
    let joint_every = ((na - 1) / 6).max(2);
    let ja = joint_every.min(na - 2);
    let joint_opening_mm = (disp_mm[node_id(ja + 1, nt - 1, nz - 1)][0]
        - disp_mm[node_id(ja, nt - 1, nz - 1)][0]).abs();
    let safety_margin = (p.concrete_strength_mpa.max(5.0)
        / max_comp.max(0.1)).min(20.0);

    let fault_slip_mm = if fault_elements > 0 {
        (fault_shear_mpa / (w.fault_factor.clamp(0.01, 1.0) * 8000.0)
            * height * 1000.0).min(500.0)
    } else { 0.0 };
    let mut result = Wall3dResult {
        na, nt, nz, nodes: wall_nodes, elements: concrete_elems,
        max_disp_mm, crown_disp_mm, max_vm_mpa: max_vm,
        max_tensile_mpa: max_ten, max_compressive_mpa: max_comp,
        cracked_frac, max_damage, arch_share,
        abutment_mn: abutment_mn.abs(), foundation_mn: foundation_mn.abs(),
        uplift_mn, seepage_m3_day, first_freq_hz,
        cg_iterations: cg_total, equilibrium_error, concrete_mm3,
        heel_tension_mpa: principal1[heel],
        toe_compression_mpa: (-p3_sum[toe] / cnt[toe].max(1.0)).max(0.0),
        joint_opening_mm, safety_margin,
        total_nodes, rock_elements: rock_elems.len(),
        fault_elements, fault_slip_mm, rock_max_vm_mpa: rock_max_vm,
        dyn_peak_crown_mm: 0.0, dyn_peak_vm_mpa: 0.0,
        dyn_amplification: 0.0, dyn_residual_damage: 0.0,
        modal_freqs_hz: [0.0; 6], dyn_series: Vec::new(),
        rock_elems,
        coords, disp_mm, von_mises, principal1, damage, pore_kpa, temp_c,
    };
    if w.dyn_on {
        run_dynamics(&mut result, &elems, &stiffness, &elem_damage,
            &node_mass, &water, &disp, &dmat, temp_mean, w, crown, ft);
    }
    result
}

/// Stress on the upstream or downstream face at angle zero, MPa, tension
/// positive: rows of [height, along the arch, up the face], base to crest.
/// For undamaged walls without joints or temperature only.
pub fn crown_face_stress(r: &Wall3dResult, w: &Wall3dParams, downstream: bool) -> Vec<[f64; 3]> {
    let node = |ia: usize, it: usize, iz: usize| (iz * r.nt + it) * r.na + ia;
    let it = if downstream { r.nt - 2 } else { 0 };
    let ia = (0..r.na - 2).find(|&ia| r.coords[node(ia + 1, 0, r.nz - 1)][0] > 0.0)
        .unwrap_or(r.na / 2);
    let nu = 0.2;
    let e = w.youngs_gpa * 1e3 * (1.0 - 0.55 * w.creep_factor);
    let lambda = e * nu / ((1.0 + nu) * (1.0 - 2.0 * nu));
    let mu = e / (2.0 * (1.0 + nu));
    let mut dmat = [[0.0f64; 6]; 6];
    for i in 0..3 {
        dmat[i][..3].fill(lambda);
        dmat[i][i] += 2.0 * mu;
        dmat[i + 3][i + 3] = mu;
    }
    let disp: Vec<f64> = r.disp_mm.iter().flatten().map(|v| v / 1000.0).collect();
    (0..r.nz - 1).map(|iz| {
        let en = [node(ia, it, iz), node(ia + 1, it, iz), node(ia + 1, it + 1, iz),
            node(ia, it + 1, iz), node(ia, it, iz + 1), node(ia + 1, it, iz + 1),
            node(ia + 1, it + 1, iz + 1), node(ia, it + 1, iz + 1)];
        let f = if downstream { [2, 3, 6, 7] } else { [0, 1, 4, 5] }.map(|k: usize| r.coords[en[k]]);
        let x = 2.0 * (0.0 - 0.5 * (f[0][0] + f[1][0])) / (f[0][0] - f[1][0]).abs();
        let s = elem_stress_at(&en, [x.clamp(-1.0, 1.0), if downstream { 1.0 } else { -1.0 }, 0.0],
            &r.coords, &disp, &dmat);
        let along = |a: [f64; 3], b: [f64; 3]| {
            let d = [0, 1, 2].map(|k| b[k] - a[k]);
            let l2 = d.iter().map(|v| v * v).sum::<f64>();
            (s[0] * d[0] * d[0] + s[1] * d[1] * d[1] + s[2] * d[2] * d[2]
                + 2.0 * (s[3] * d[0] * d[1] + s[4] * d[1] * d[2] + s[5] * d[2] * d[0])) / l2
        };
        let z = f.iter().map(|c| c[2]).sum::<f64>() / 4.0;
        [z, along(f[0], f[1]), along(f[0], f[2])]
    }).collect()
}

/// Undamaged elastic stress at the element centroid, D·(ε − ε_thermal).
fn wall_stress(
    e: &WallElem, coords: &[[f64; 3]], disp: &[f64], dmat: &[[f64; 6]; 6],
    temp_c: &[f64], temp_mean: f64,
) -> [f64; 6] {
    let mut s = elem_centroid_stress(&e.nodes, coords, disp, dmat);
    if !e.rock {
        let t = e.nodes.iter().map(|&n| temp_c[n]).sum::<f64>() / 8.0;
        let eps = 1.0e-5 * (t - temp_mean) * THERMAL_FACTOR;
        for v in &mut s[..3] { *v -= (dmat[0][0] + 2.0 * dmat[0][1]) * eps; }
    }
    s
}

fn elem_centroid_stress(
    en: &[usize; 8], coords: &[[f64; 3]], disp: &[f64],
    dmat: &[[f64; 6]; 6],
) -> [f64; 6] {
    elem_stress_at(en, [0.0; 3], coords, disp, dmat)
}

/// Stress (xx, yy, zz, xy, yz, zx) inside an element at natural coordinates
/// `at`, each from -1 to 1: along the arch, upstream to downstream, upwards.
fn elem_stress_at(
    en: &[usize; 8], at: [f64; 3], coords: &[[f64; 3]], disp: &[f64],
    dmat: &[[f64; 6]; 6],
) -> [f64; 6] {
    let corner_signs = [
        (-1.,-1.,-1.),(1.,-1.,-1.),(1.,1.,-1.),(-1.,1.,-1.),
        (-1.,-1.,1.),(1.,-1.,1.),(1.,1.,1.),(-1.,1.,1.),
    ];
    let mut dn_dxi = [[0.0f64; 3]; 8];
    for c in 0..8 {
        let (sx, sy, sz) = corner_signs[c];
        let (x, y, z) = (1.0 + sx * at[0], 1.0 + sy * at[1], 1.0 + sz * at[2]);
        dn_dxi[c] = [0.125 * sx * y * z, 0.125 * sy * x * z, 0.125 * sz * x * y];
    }
    let mut jac = [[0.0f64; 3]; 3];
    for c in 0..8 { for i in 0..3 { for j in 0..3 {
        jac[i][j] += dn_dxi[c][j] * coords[en[c]][i];
    }}}
    let det = jac[0][0] * (jac[1][1] * jac[2][2] - jac[1][2] * jac[2][1])
        - jac[0][1] * (jac[1][0] * jac[2][2] - jac[1][2] * jac[2][0])
        + jac[0][2] * (jac[1][0] * jac[2][1] - jac[1][1] * jac[2][0]);
    if det.abs() < 1e-9 { return [0.0; 6]; }
    let inv = [
        [(jac[1][1]*jac[2][2]-jac[1][2]*jac[2][1])/det,
         (jac[0][2]*jac[2][1]-jac[0][1]*jac[2][2])/det,
         (jac[0][1]*jac[1][2]-jac[0][2]*jac[1][1])/det],
        [(jac[1][2]*jac[2][0]-jac[1][0]*jac[2][2])/det,
         (jac[0][0]*jac[2][2]-jac[0][2]*jac[2][0])/det,
         (jac[0][2]*jac[1][0]-jac[0][0]*jac[1][2])/det],
        [(jac[1][0]*jac[2][1]-jac[1][1]*jac[2][0])/det,
         (jac[0][1]*jac[2][0]-jac[0][0]*jac[2][1])/det,
         (jac[0][0]*jac[1][1]-jac[0][1]*jac[1][0])/det],
    ];
    let mut strain = [0.0f64; 6];
    for c in 0..8 {
        let mut dn = [0.0f64; 3];
        for i in 0..3 { for j in 0..3 { dn[i] += inv[j][i] * dn_dxi[c][j]; } }
        let u = [disp[3*en[c]], disp[3*en[c]+1], disp[3*en[c]+2]];
        strain[0] += dn[0] * u[0];
        strain[1] += dn[1] * u[1];
        strain[2] += dn[2] * u[2];
        strain[3] += dn[1] * u[0] + dn[0] * u[1];
        strain[4] += dn[2] * u[1] + dn[1] * u[2];
        strain[5] += dn[2] * u[0] + dn[0] * u[2];
    }
    let mut stress = [0.0f64; 6];
    for i in 0..6 {
        stress[i] = (0..6).map(|k| dmat[i][k] * strain[k]).sum();
    }
    stress
}


/// Modal time-history seismic dynamics (reduced-order Ritz).
/// Basis shapes -> mass orthonormalisation -> projected stiffness ->
/// Jacobi eigen -> modal Newmark integration under a synthetic
/// spectrum-shaped accelerogram. Added water mass is already in
/// node_mass. Screening dynamics, not nonlinear time-history FSI.
#[allow(clippy::too_many_arguments)]
fn run_dynamics(
    result: &mut Wall3dResult, elems: &[WallElem], stiffness: &BlockMatrix,
    elem_damage: &[f64], node_mass: &[f64], water: &AddedMass, static_disp: &[f64],
    dmat: &[[f64; 6]; 6], temp_mean: f64, w: &Wall3dParams,
    crown: usize, ft: f64,
) {
    let total_nodes = result.total_nodes;
    let dof = total_nodes * 3;
    let hash01 = |seed: u64, k: u64| -> f64 {
        let mut x = seed ^ k.wrapping_mul(0x9E3779B97F4A7C15);
        x ^= x >> 30; x = x.wrapping_mul(0xBF58476D1CE4E5B9);
        x ^= x >> 27; x = x.wrapping_mul(0x94D049BB133111EB);
        x ^= x >> 31;
        (x >> 11) as f64 / (1u64 << 53) as f64
    };
    // Concrete and water together.
    let inertia = |a: &[f64]| -> Vec<f64> {
        let mut f: Vec<f64> = (0..dof).map(|i| node_mass[i / 3] * a[i]).collect();
        water.add(a, &mut f);
        f
    };
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    // Load-dependent Ritz vectors (Wilson): the first two answer uniform
    // downstream and vertical ground motion, the rest come from inverse
    // iteration, so the subspace converges to the lowest excited modes.
    let block_inv: Vec<[f64; 9]> = (0..total_nodes).map(|n|
        invert3(&stiffness.val[stiffness.diag(n)])).collect();
    let precondition = |r: &[f64]| -> Vec<f64> {
        let mut z = vec![0.0f64; dof];
        for n in 0..total_nodes { for a in 0..3 {
            z[3*n+a] = (0..3).map(|b| block_inv[n][3*a+b] * r[3*n+b]).sum();
        }}
        z
    };
    let solve = |f: &[f64]| -> Vec<f64> {
        let mut x = vec![0.0f64; dof];
        let mut r = f.to_vec();
        let mut z = precondition(&r);
        let mut d = z.clone();
        let mut rz: f64 = r.iter().zip(&z).map(|(a, b)| a * b).sum();
        // Loose tolerance is enough: the projected stiffness is exact, so
        // frequency error is second order in the vector error.
        let stop = 1e-4 * f.iter().map(|v| v * v).sum::<f64>().sqrt();
        for _ in 0..900 {
            let ad = stiffness.mul(&d);
            let dad: f64 = d.iter().zip(&ad).map(|(a, b)| a * b).sum();
            if dad <= 0.0 { break; }
            let step = rz / dad;
            for i in 0..dof { x[i] += step * d[i]; r[i] -= step * ad[i]; }
            if r.iter().map(|v| v * v).sum::<f64>().sqrt() <= stop { break; }
            z = precondition(&r);
            let next: f64 = r.iter().zip(&z).map(|(a, b)| a * b).sum();
            let beta = next / rz;
            rz = next;
            for i in 0..dof { d[i] = z[i] + beta * d[i]; }
        }
        x
    };
    // With 8 vectors the fourth frequency came out a quarter too high; 16 give
    // the same first five as 24.
    let nb = 16usize;
    let mut phi: Vec<Vec<f64>> = Vec::new();
    for b in 0..nb {
        let load = inertia(&(0..dof).map(|i| match b {
            0 => if i % 3 == 1 { 1.0 } else { 0.0 },
            1 => if i % 3 == 2 { 1.0 } else { 0.0 },
            // Cross-valley motion seeds the antisymmetric family.
            2 => if i % 3 == 0 { 1.0 } else { 0.0 },
            _ => phi[b - 3][i],
        }).collect::<Vec<f64>>());
        let mut v = solve(&load);
        // Mass-orthonormalise, twice for numerical orthogonality.
        for _ in 0..2 {
            let f = inertia(&v);
            for q in &phi {
                let coef = dot(&f, q);
                for i in 0..dof { v[i] -= coef * q[i]; }
            }
        }
        let norm = dot(&inertia(&v), &v).sqrt();
        if !(norm > 0.0) { break; }
        for x in &mut v { *x /= norm; }
        phi.push(v);
    }
    let nm = phi.len();
    if nm == 0 { return; }
    // Projected stiffness + Jacobi eigen decomposition.
    let kphi: Vec<Vec<f64>> = phi.iter().map(|v| stiffness.mul(v)).collect();
    let mut kr = vec![vec![0.0f64; nm]; nm];
    for i in 0..nm { for j in 0..nm {
        kr[i][j] = phi[i].iter().zip(&kphi[j]).map(|(a, b)| a * b).sum();
    }}
    for i in 0..nm { for j in i+1..nm {
        let avg = 0.5 * (kr[i][j] + kr[j][i]);
        kr[i][j] = avg; kr[j][i] = avg;
    }}
    let (eigen, vecs) = symmetric_eigen(&kr);
    let mut order: Vec<usize> = (0..nm).collect();
    order.sort_by(|&a, &b| eigen[a].total_cmp(&eigen[b]));
    let omega: Vec<f64> = order.iter()
        .map(|&i| eigen[i].max(1e-6).sqrt()).collect();
    for i in 0..6.min(nm) {
        result.modal_freqs_hz[i] = omega[i] / (2.0 * std::f64::consts::PI);
    }
    if nm > 0 {
        result.first_freq_hz = result.modal_freqs_hz[0];
    }
    // Mode shapes Psi_i = sum_b phi_b * V[b][order_i].
    let psi: Vec<Vec<f64>> = order.iter().map(|&oi| {
        let mut v = vec![0.0f64; dof];
        for b in 0..nm {
            let coef = vecs[b][oi];
            for i in 0..dof { v[i] += coef * phi[b][i]; }
        }
        v
    }).collect();
    // Participation: downstream (y) + 0.5 vertical ground motion.
    let gamma: Vec<f64> = psi.iter().map(|mode| {
        let f = inertia(mode);
        (0..total_nodes).map(|n| f[3*n+1] + 0.5 * f[3*n+2]).sum()
    }).collect();

    // Synthetic accelerogram: filtered sinusoid sum, envelope, PGA scale.
    let duration = w.dyn_duration_s.clamp(4.0, 40.0);
    let dt = 0.01f64;
    let steps = (duration / dt) as usize;
    let comps: Vec<(f64, f64, f64)> = (0..48).map(|k| {
        let f = 0.3 * (40.0f64).powf(k as f64 / 47.0); // 0.3..12 Hz
        let amp = 1.0 / (1.0 + (f / 3.0).powi(2)).sqrt();
        (f, amp, hash01(w.dyn_seed, k as u64) * 6.283185307)
    }).collect();
    let mut accel = vec![0.0f64; steps + 1];
    for (s, a) in accel.iter_mut().enumerate() {
        let t = s as f64 * dt;
        let env = ((t / (0.22 * duration)).min(1.0)).powi(2)
            * (-((t - 0.30 * duration).max(0.0)) / (0.28 * duration)).exp();
        *a = env * comps.iter().map(|&(f, amp, ph)|
            amp * (6.283185307 * f * t + ph).sin()).sum::<f64>();
    }
    let peak_a = accel.iter().map(|v| v.abs()).fold(0.0, f64::max).max(1e-9);
    let pga = w.pga_g.clamp(0.01, 1.2) * 9.81;
    for a in &mut accel { *a *= pga / peak_a; }

    // Modal Newmark average-acceleration integration.
    let zeta = w.damping_ratio.clamp(0.005, 0.25);
    let mut q = vec![0.0f64; nm];
    let mut qd = vec![0.0f64; nm];
    let mut qdd = vec![0.0f64; nm];
    let mut q_peak = vec![0.0f64; nm];
    let sample_every = (steps / 200).max(1);
    let mut series: Vec<[f64; 4]> = Vec::new();
    let mut peak_crown = result.crown_disp_mm.abs();
    for s in 0..=steps {
        let ag = accel[s];
        if s % sample_every == 0 || s == steps {
            let crown_dyn: f64 = (0..nm)
                .map(|i| psi[i][3*crown+1] * q[i]).sum::<f64>() * 1000.0;
            let shear_mn: f64 = (0..nm)
                .map(|i| gamma[i] * omega[i].powi(2) * q[i]).sum::<f64>()
                / 1.0e6;
            series.push([s as f64 * dt, ag / 9.81,
                result.crown_disp_mm + crown_dyn, shear_mn]);
            peak_crown = peak_crown
                .max((result.crown_disp_mm + crown_dyn).abs());
        }
        if s == steps { break; }
        let ag_next = accel[s + 1];
        for i in 0..nm {
            let om = omega[i];
            // qdd + 2 zeta om qd + om^2 q = -gamma * ag
            let a0 = 4.0 / (dt * dt);
            let a1 = 2.0 / dt;
            let k_eff = om * om + a0 + 2.0 * zeta * om * a1;
            let load = -gamma[i] * ag_next
                + (a0 * q[i] + 2.0 * a1 * qd[i] + qdd[i])
                + 2.0 * zeta * om * (a1 * q[i] + qd[i]);
            let q_next = load / k_eff;
            let qdd_next = a0 * (q_next - q[i]) - 2.0 * a1 * qd[i] - qdd[i];
            let qd_next = qd[i] + 0.5 * dt * (qdd[i] + qdd_next);
            q[i] = q_next; qd[i] = qd_next; qdd[i] = qdd_next;
            q_peak[i] = q_peak[i].max(q[i].abs());
        }
    }
    result.dyn_series = series;
    result.dyn_peak_crown_mm = peak_crown;
    result.dyn_amplification = peak_crown
        / result.crown_disp_mm.abs().max(1.0);
    // Peak stress: static state plus SRSS of modal peak stresses, combined
    // component by component in the static direction.
    let modal_peak: Vec<Vec<f64>> = (0..nm).map(|m|
        psi[m].iter().map(|v| v * q_peak[m]).collect()).collect();
    let mut peak_vm = 0.0f64;
    let mut residual = 0.0f64;
    for (ei, e) in elems.iter().enumerate().filter(|(_, e)| !e.rock) {
        let mut dynamic = [0.0f64; 6];
        for field in &modal_peak {
            let ds = elem_centroid_stress(&e.nodes, &result.coords, field, dmat);
            for k in 0..6 { dynamic[k] += ds[k] * ds[k]; }
        }
        let st = wall_stress(e, &result.coords, static_disp, dmat,
            &result.temp_c, temp_mean);
        let carried = e.joint_scale * (1.0 - elem_damage[ei]);
        let s: [f64; 6] = std::array::from_fn(|k|
            (st[k] + dynamic[k].sqrt() * if st[k] >= 0.0 { 1.0 } else { -1.0 }) * carried);
        let vm = (0.5 * ((s[0]-s[1]).powi(2) + (s[1]-s[2]).powi(2)
            + (s[2]-s[0]).powi(2))
            + 3.0 * (s[3].powi(2) + s[4].powi(2) + s[5].powi(2))).sqrt()
            / 1e6;
        peak_vm = peak_vm.max(vm);
        let (p1, _) = principal_stresses(&s);
        residual = residual.max(elem_damage[ei]);
        if p1 > ft { residual = residual.max((1.0 - ft / p1).min(0.92)); }
    }
    result.dyn_peak_vm_mpa = peak_vm;
    result.dyn_residual_damage = residual;
    // Fault slip grows under dynamic shear (screening estimate).
    if result.fault_elements > 0 {
        result.fault_slip_mm *= 1.0 + 2.5 * w.pga_g.clamp(0.0, 1.2);
    }
}
