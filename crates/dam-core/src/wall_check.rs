//! The 3D wall model against three real arch dams. Nothing here is fitted:
//! shapes, stiffness, density and water level are the published ones. Sources
//! are in data/README.md ("Arch dams for testing the wall model").

use crate::sites::{DamShape, MONTICELLO, MORROW_POINT, XIANG_HONG_DIAN};
use crate::wall3d::{crown_face_stress, wall3d, Wall3dParams, Wall3dResult};
use crate::{DamType, Params};

const FT: f64 = 0.3048;
/// Million psi and million tonnes-force per square metre, in GPa.
const MPSI: f64 = 6.894757;
const MT_M2: f64 = 9.80665;
const PSI_MPA: f64 = 6.894757e-3;

/// One published setting: stiffness of concrete and rock, water, density.
#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub dam: &'static DamShape, pub concrete_gpa: f64, pub rock_gpa: f64,
    pub water_m: f64, pub density: f64,
    /// Natural frequencies measured or calculated by others, Hz, lowest first.
    pub published_hz: &'static [f64],
}

/// Shaken in place. Monticello and Xiang Hong Dian have the stiffness its authors
/// found by fitting their own model; Morrow Point has the one of drilled cores.
/// Morrow Point's higher resonances are left out: the report traces them to the
/// compressibility of water, which this model has not.
pub static MEASURED: [Case; 3] = [
    Case { dam: &MONTICELLO, concrete_gpa: 4.262 * MPSI, rock_gpa: 4.262 * MPSI,
        water_m: 271.2 * FT, density: 2403.0, published_hz: &[3.12, 3.55, 4.70, 6.00] },
    Case { dam: &MORROW_POINT, concrete_gpa: 5.0 * MPSI, rock_gpa: 3.8 * MPSI,
        water_m: 456.0 * FT, density: 2403.0, published_hz: &[2.95, 3.30] },
    Case { dam: &XIANG_HONG_DIAN, concrete_gpa: 3.555 * MT_M2, rock_gpa: 1.3 * 3.555 * MT_M2,
        water_m: 71.0, density: 2400.0, published_hz: &[4.1, 4.3, 5.1, 6.0] },
];

/// Calculated by others without water, which tests concrete and rock alone.
pub static CALCULATED_EMPTY: [Case; 3] = [
    Case { dam: &MONTICELLO, concrete_gpa: 4.141 * MPSI, rock_gpa: 4.141 * MPSI,
        water_m: 0.0, density: 2403.0, published_hz: &[3.850, 4.244, 5.467, 6.686] },
    Case { dam: &MORROW_POINT, concrete_gpa: 4.0 * MPSI, rock_gpa: 4.0 * MPSI,
        water_m: 0.0, density: 2483.0, published_hz: &[1.0 / 0.292, 1.0 / 0.256] },
    Case { dam: &XIANG_HONG_DIAN, concrete_gpa: 3.555 * MT_M2, rock_gpa: 1.3 * 3.555 * MT_M2,
        water_m: 0.0, density: 2400.0, published_hz: &[4.398, 4.620, 5.379, 6.140] },
];

/// Lowest two frequencies the Morrow Point report calculates for the full
/// reservoir when its own model also takes water as incompressible, Hz.
pub const MORROW_POINT_THEIR_MODEL_HZ: [f64; 2] = [3.30, 3.31];

/// Stress lines of the Monticello example in the EADAP manual at the crown: weight
/// and water to elevation 420 ft, read off the contour plots. Each point is
/// (depth below the crest as a share of the height, stress in psi, tension
/// positive), for the upstream and downstream face, along the arch and upwards.
struct Lines { downstream: bool, upwards: bool, points: &'static [(f64, f64)] }
static MONTICELLO_LINES: [Lines; 4] = [
    Lines { downstream: false, upwards: false, points: &[(0.0, -200.0), (0.182, -250.0),
        (0.433, -250.0), (0.584, -200.0), (0.691, -150.0), (0.784, -100.0), (0.869, -50.0),
        (0.939, 0.0)] },
    Lines { downstream: true, upwards: false, points: &[(0.226, -100.0), (0.460, -50.0)] },
    Lines { downstream: false, upwards: true, points: &[(0.074, -50.0), (0.168, -100.0),
        (0.272, -150.0), (0.499, -150.0), (0.601, -100.0), (0.679, -50.0), (0.75, 0.0),
        (0.817, 50.0), (0.868, 100.0), (0.922, 150.0), (0.97, 200.0)] },
    Lines { downstream: true, upwards: true, points: &[(0.02, 0.0), (0.455, 0.0),
        (0.534, -50.0), (0.593, -100.0), (0.652, -150.0), (0.709, -200.0), (0.772, -250.0),
        (0.821, -300.0), (0.875, -350.0), (0.965, -400.0)] },
];

/// Solves one case; `rock_body` false puts the dam on the narrow rock blocks of
/// the generic wall.
pub fn solve_case(c: &Case, density: usize, frequencies: bool, rock_body: bool)
    -> (Wall3dResult, Wall3dParams) {
    let crest = c.dam.at(c.dam.height());
    let p = Params {
        dam_type: DamType::Arch, height_m: c.dam.height(),
        crest_len_m: crest.r_up * (crest.left_deg + crest.right_deg).to_radians(),
        base_width_m: c.dam.at(0.0).thick, concrete_density: c.density,
        tailwater_m: 0.0, ..Default::default()
    };
    let w = Wall3dParams {
        density, water_frac: c.water_m / c.dam.height(), thermal_delta_c: 0.0,
        sediment_m: 0.0, ice_kn_m: 0.0, seismic_g: 0.0, creep_factor: 0.0, joint_factor: 1.0,
        damage_on: false, seepage_on: false, rock_on: true, fault_on: false,
        youngs_gpa: c.concrete_gpa, rock_ratio: c.rock_gpa / c.concrete_gpa,
        dyn_on: frequencies, site: Some(c.dam), rock_body, ..Default::default()
    };
    (wall3d(&p, &w), w)
}

/// Monticello under weight and water next to the published stress lines.
#[derive(Clone, Debug, Default)]
pub struct StressCheck {
    /// (downstream face, upwards, height in m, published MPa, model MPa)
    pub points: Vec<(bool, bool, f64, f64, f64)>,
    /// Typical (root mean square) difference, MPa.
    pub off_mpa: f64,
    pub crest_mm: f64,
}

pub fn monticello_stress(density: usize, rock_body: bool) -> StressCheck {
    let case = Case { dam: &MONTICELLO, concrete_gpa: 3.0 * MPSI, rock_gpa: 3.0 * MPSI,
        water_m: 255.0 * FT, density: 2403.0, published_hz: &[] };
    let (r, w) = solve_case(&case, density, false, rock_body);
    let mut points = Vec::new();
    for l in &MONTICELLO_LINES {
        let rows = crown_face_stress(&r, &w, l.downstream);
        let k = if l.upwards { 2 } else { 1 };
        for &(depth, psi) in l.points {
            let z = MONTICELLO.height() * (1.0 - depth);
            let i = rows.iter().rposition(|q| q[0] <= z).unwrap_or(0).min(rows.len() - 2);
            let f = ((z - rows[i][0]) / (rows[i + 1][0] - rows[i][0])).clamp(0.0, 1.0);
            points.push((l.downstream, l.upwards, z, psi * PSI_MPA,
                rows[i][k] + (rows[i + 1][k] - rows[i][k]) * f));
        }
    }
    let off = points.iter().map(|q| (q.4 - q.3).powi(2)).sum::<f64>() / points.len() as f64;
    StressCheck { points, off_mpa: off.sqrt(), crest_mm: r.crown_disp_mm }
}

/// Model frequencies of a case, as many as were published.
pub fn frequencies(c: &Case, density: usize) -> Vec<f64> {
    solve_case(c, density, true, true).0.modal_freqs_hz[..c.published_hz.len()].to_vec()
}
