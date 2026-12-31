//! Real arch dams for testing the 3D wall model: shape, material and load as
//! published, next to what others computed or measured. Sources are in
//! data/README.md ("Arch dams for testing the wall model").

/// One horizontal arch, metres and degrees; the angles to the rock are taken
/// at the centre of the crest arch. `up` is how far the upstream face
/// stands upstream of the crest's upstream face at the crown.
#[derive(Clone, Copy, Debug)]
pub struct Arch {
    pub z: f64, pub up: f64, pub r_up: f64, pub r_down: f64,
    pub thick: f64, pub left_deg: f64, pub right_deg: f64,
}

/// Shape of a real dam, arches listed from the base up; z is above the base.
#[derive(Debug)]
pub struct DamShape { pub name: &'static str, pub arches: &'static [Arch] }

impl DamShape {
    pub fn height(&self) -> f64 { self.arches[self.arches.len() - 1].z }
    /// Arch at height z, linear between the listed ones.
    pub fn at(&self, z: f64) -> Arch {
        let a = self.arches;
        let i = a.iter().rposition(|r| r.z <= z).unwrap_or(0).min(a.len() - 2);
        let f = ((z - a[i].z) / (a[i + 1].z - a[i].z)).clamp(0.0, 1.0);
        let m = |x: f64, y: f64| x + (y - x) * f;
        let (p, q) = (a[i], a[i + 1]);
        Arch { z, up: m(p.up, q.up), r_up: m(p.r_up, q.r_up), r_down: m(p.r_down, q.r_down),
            thick: m(p.thick, q.thick), left_deg: m(p.left_deg, q.left_deg),
            right_deg: m(p.right_deg, q.right_deg) }
    }
    /// Plan position (across the valley, downstream) of the upstream and the
    /// downstream face where the ray at angle `deg` from the crest's centre
    /// crosses them at height z.
    pub fn faces(&self, deg: f64, z: f64) -> [[f64; 2]; 2] {
        let (sin, cos) = deg.to_radians().sin_cos();
        let crest = self.at(self.height());
        let origin = crest.r_up - crest.up;
        let a = self.at(z);
        [(a.r_up, a.r_up - a.up), (a.r_down, a.thick - a.up + a.r_down)].map(|(r, centre)| {
            let d = origin - centre;
            let t = d * cos + (r * r - (d * sin).powi(2)).sqrt();
            [t * sin, origin - t * cos]
        })
    }
    /// Height at which the rock meets the dam at angle `deg` (negative = left).
    pub fn rock_z(&self, deg: f64) -> f64 {
        let side = |r: &Arch| if deg < 0.0 { r.left_deg } else { r.right_deg };
        let d = deg.abs();
        if d <= side(&self.arches[0]) { return 0.0; }
        for w in self.arches.windows(2) {
            let (lo, hi) = (side(&w[0]), side(&w[1]));
            if d <= hi { return w[0].z + (w[1].z - w[0].z) * (d - lo) / (hi - lo).max(1e-9); }
        }
        self.height()
    }
}

const FT: f64 = 0.3048;
const fn ft(z: f64, up: f64, r_up: f64, r_down: f64, thick: f64, l: f64, r: f64) -> Arch {
    Arch { z: z * FT, up: up * FT, r_up: r_up * FT, r_down: r_down * FT,
        thick: thick * FT, left_deg: l, right_deg: r }
}

/// Reclamation, Design of Arch Dams (1977), figure C-7. Fillets left out. The
/// base is a point there; 2 degrees keep the mesh regular.
pub static MONTICELLO: DamShape = DamShape { name: "Monticello", arches: &[
    ft(0.0, 12.0, 512.0, 426.16, 85.84, 2.0, 2.0),
    ft(35.0, 12.0, 512.0, 437.56, 74.44, 12.0, 16.0),
    ft(85.0, 12.0, 512.0, 451.90, 60.10, 22.0, 28.0),
    ft(135.0, 12.0, 512.0, 464.00, 48.00, 31.0, 39.0),
    ft(185.0, 12.0, 512.0, 473.92, 38.08, 41.0, 48.0),
    ft(235.0, 9.24, 509.24, 481.72, 27.52, 49.0, 55.0),
    ft(291.0, 0.0, 500.0, 488.0, 12.0, 54.0, 60.0),
] };

/// Hall and Chopra, UCB/EERC-80/39, table 8.1 (both halves averaged).
pub static MORROW_POINT: DamShape = DamShape { name: "Morrow Point", arches: &[
    ft(0.0, 34.4, 234.8, 136.6, 51.6, 13.25, 13.25),
    ft(93.0, 49.0, 266.7, 171.3, 51.7, 26.5, 26.5),
    ft(186.0, 52.9, 296.5, 210.8, 50.3, 33.0, 33.0),
    ft(279.0, 46.3, 324.9, 258.0, 47.1, 39.5, 39.5),
    ft(372.0, 28.9, 352.8, 316.1, 35.3, 47.85, 47.85),
    ft(465.0, 0.0, 375.0, 363.0, 12.0, 56.2, 56.2),
] };

const fn xhd(z: f64, thick: f64, l: f64, r: f64) -> Arch {
    Arch { z, up: 0.0, r_up: 180.0, r_down: 180.0 - thick, thick, left_deg: l, right_deg: r }
}
/// Clough and others, UCB/EERC-84/02: radii from the text, thickness read from
/// the section (figure 2.4), valley from the mesh (figure 3.1).
pub static XIANG_HONG_DIAN: DamShape = DamShape { name: "Xiang Hong Dian", arches: &[
    xhd(0.0, 39.0, 2.0, 20.0),
    xhd(12.3, 33.5, 16.0, 26.0),
    xhd(22.2, 28.0, 27.9, 32.9),
    xhd(37.3, 20.3, 34.0, 37.9),
    xhd(44.1, 17.2, 37.0, 40.0),
    xhd(57.6, 11.2, 40.9, 45.0),
    xhd(71.1, 7.4, 46.0, 50.0),
    xhd(87.5, 5.0, 57.5, 57.5),
] };
