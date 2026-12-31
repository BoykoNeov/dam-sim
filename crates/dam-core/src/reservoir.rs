//! Water moving with the dam: added mass of an incompressible reservoir.
//!
//! The reservoir is the valley at the upstream face carried straight upstream
//! for three water depths, as in the reports the wall is tested against. The
//! Laplace equation for the pressure is solved on trilinear bricks; the layers
//! are eliminated one by one from the far end towards the dam.

/// Points of the reservoir across the valley and up the face.
const NA: usize = 17;
const NZ: usize = 13;
/// Upstream layer faces, in water depths.
const LAYERS: [f64; 9] = [0.0, 0.06, 0.15, 0.28, 0.47, 0.75, 1.2, 1.9, 3.0];

pub(crate) struct AddedMass {
    /// For each water point: the wall nodes that push it, as (dof, area) pairs.
    push: Vec<Vec<(usize, f64)>>,
    /// Pressure at water point i for a unit flow at point j, times density.
    pressure: Vec<Vec<f64>>,
}

impl AddedMass {
    pub fn none() -> Self { AddedMass { push: Vec::new(), pressure: Vec::new() } }

    /// `face(ia, iz)` gives node number and position on the upstream face,
    /// `na` by `nz` points; the water stands at height `water_z`.
    pub fn new(na: usize, nz: usize, water_z: f64,
        face: impl Fn(usize, usize) -> (usize, [f64; 3])) -> Self {
        let bottom = (0..na).map(|ia| face(ia, 0).1[2]).fold(f64::MAX, f64::min);
        let depth = water_z - bottom;
        if depth < 0.02 * (face(na / 2, nz - 1).1[2] - bottom) { return Self::none(); }
        // Position of the water points as mixtures of wall nodes.
        let mut mix: Vec<Vec<(usize, f64)>> = Vec::with_capacity(NA * NZ);
        let mut at: Vec<[f64; 3]> = Vec::with_capacity(NA * NZ);
        for k in 0..NZ { for j in 0..NA {
            let x = j as f64 / (NA - 1) as f64 * (na - 1) as f64;
            let ia = (x as usize).min(na - 2);
            let fx = x - ia as f64;
            // Along a column the wall nodes are evenly spaced or graded; find
            // the height wanted by walking up the column.
            let col = |iz: usize| {
                let (a, b) = (face(ia, iz).1, face(ia + 1, iz).1);
                [0, 1, 2].map(|d| a[d] + (b[d] - a[d]) * fx)
            };
            let z0 = col(0)[2];
            let top = water_z.min(col(nz - 1)[2]).max(z0 + 0.01 * depth);
            let z = z0 + (top - z0) * k as f64 / (NZ - 1) as f64;
            let iz = (1..nz - 1).rfind(|&i| col(i)[2] <= z).unwrap_or(0);
            let (lo, hi) = (col(iz), col(iz + 1));
            let fz = ((z - lo[2]) / (hi[2] - lo[2])).clamp(0.0, 1.0);
            at.push([0, 1, 2].map(|d| lo[d] + (hi[d] - lo[d]) * fz));
            mix.push(vec![(face(ia, iz).0, (1.0 - fx) * (1.0 - fz)),
                (face(ia + 1, iz).0, fx * (1.0 - fz)),
                (face(ia, iz + 1).0, (1.0 - fx) * fz), (face(ia + 1, iz + 1).0, fx * fz)]);
        }}
        // Area vector of each water point on the dam face.
        let id = |j: usize, k: usize| k * NA + j;
        let mut area = vec![[0.0f64; 3]; NA * NZ];
        for k in 0..NZ - 1 { for j in 0..NA - 1 {
            let q = [id(j, k), id(j + 1, k), id(j + 1, k + 1), id(j, k + 1)];
            let d = |a: usize, b: usize| [0, 1, 2].map(|i| at[q[b]][i] - at[q[a]][i]);
            let (u, v) = (d(0, 2), d(1, 3));
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            for &p in &q { for i in 0..3 { area[p][i] += n[i] / 8.0; } }
        }}
        // The top row is the free surface, where the pressure is zero.
        let m = NA * (NZ - 1);
        let mut s = vec![vec![0.0f64; m]; m];
        for l in (0..LAYERS.len() - 1).rev() {
            let (near, across) = layer(&at, LAYERS[l] * depth, LAYERS[l + 1] * depth);
            // Far side of this layer meets what is already eliminated.
            for i in 0..m { for j in 0..m { s[i][j] += near[1][i][j]; } }
            let inv = inverse(s);
            // near - across * inv * across^T
            let half: Vec<Vec<f64>> = across.iter().map(|row| {
                let mut out = vec![0.0; m];
                for (k, &c) in row.iter().enumerate().filter(|(_, c)| **c != 0.0) {
                    for j in 0..m { out[j] += c * inv[k][j]; }
                }
                out
            }).collect();
            s = near[0].clone();
            for i in 0..m { for (j, row) in across.iter().enumerate() {
                s[i][j] -= row.iter().zip(&half[i]).map(|(a, b)| a * b).sum::<f64>();
            }}
        }
        let mut pressure = inverse(s);
        for row in &mut pressure { for v in row { *v *= 1000.0; } }
        let push = (0..m).map(|i| mix[i].iter().filter(|(_, f)| *f > 0.0)
            .flat_map(|&(n, f)| (0..3).map(move |d| (3 * n + d, f, d)))
            .map(|(dof, f, d)| (dof, f * area[i][d])).collect()).collect();
        AddedMass { push, pressure }
    }

    /// Adds the inertia force of the water for wall accelerations `a`.
    pub fn add(&self, a: &[f64], out: &mut [f64]) {
        let flow: Vec<f64> = self.push.iter()
            .map(|p| p.iter().map(|&(dof, w)| w * a[dof]).sum()).collect();
        for (p, row) in self.push.iter().zip(&self.pressure) {
            let pressure: f64 = row.iter().zip(&flow).map(|(k, q)| k * q).sum();
            for &(dof, w) in p { out[dof] += w * pressure; }
        }
    }
}

/// Inertia force, N, of water `h` deep in front of a straight wall that moves
/// with 1 m/s2; a check against Westergaard's exact answer.
pub fn flat_wall_water_force(na: usize, nz: usize, h: f64, len: f64) -> f64 {
    let water = AddedMass::new(na, nz, h, |ia, iz| (iz * na + ia,
        [len * ia as f64 / (na - 1) as f64, 0.0, h * iz as f64 / (nz - 1) as f64]));
    let a: Vec<f64> = (0..3 * na * nz).map(|i| if i % 3 == 1 { 1.0 } else { 0.0 }).collect();
    let mut f = vec![0.0; a.len()];
    water.add(&a, &mut f);
    f.iter().skip(1).step_by(3).sum()
}

/// Stiffness of one layer between two upstream distances: near-near and
/// far-far blocks, and near-far.
#[allow(clippy::type_complexity)]
fn layer(at: &[[f64; 3]], from: f64, to: f64) -> ([Vec<Vec<f64>>; 2], Vec<Vec<f64>>) {
    let m = NA * (NZ - 1);
    let mut same = [vec![vec![0.0; m]; m], vec![vec![0.0; m]; m]];
    let mut across = vec![vec![0.0; m]; m];
    let g = 1.0 / 3f64.sqrt();
    let sign = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
    for k in 0..NZ - 1 { for j in 0..NA - 1 {
        let q = [k * NA + j, k * NA + j + 1, (k + 1) * NA + j + 1, (k + 1) * NA + j];
        let pos = |c: usize| {
            let p = at[q[c % 4]];
            [p[0], p[1] - if c < 4 { from } else { to }, p[2]]
        };
        for gp in 0..8 {
            let x = [0, 1, 2].map(|b| if gp >> b & 1 == 1 { g } else { -g });
            let grad: [[f64; 3]; 8] = std::array::from_fn(|c| {
                let ((a, b), t) = (sign[c % 4], if c < 4 { -1.0 } else { 1.0 });
                [a * (1. + b * x[1]) * (1. + t * x[2]) / 8., b * (1. + a * x[0]) * (1. + t * x[2]) / 8.,
                    t * (1. + a * x[0]) * (1. + b * x[1]) / 8.]
            });
            let mut jac = [0.0f64; 9];
            for c in 0..8 { let p = pos(c); for r in 0..3 { for s in 0..3 {
                jac[3 * r + s] += p[r] * grad[c][s];
            }}}
            let det = jac[0] * (jac[4] * jac[8] - jac[5] * jac[7])
                - jac[1] * (jac[3] * jac[8] - jac[5] * jac[6])
                + jac[2] * (jac[3] * jac[7] - jac[4] * jac[6]);
            let inv = crate::wall3d::invert3(&jac);
            let d: [[f64; 3]; 8] = std::array::from_fn(|c| std::array::from_fn(|r|
                (0..3).map(|s| inv[3 * s + r] * grad[c][s]).sum()));
            for a in 0..8 { for b in 0..8 {
                let (i, h) = (q[a % 4], q[b % 4]);
                if i >= m || h >= m { continue; }
                let v = det.abs() * (0..3).map(|r| d[a][r] * d[b][r]).sum::<f64>();
                match (a < 4, b < 4) {
                    (true, true) => same[0][i][h] += v,
                    (false, false) => same[1][i][h] += v,
                    (true, false) => across[i][h] += v,
                    _ => {}
                }
            }}
        }
    }}
    (same, across)
}

/// Inverse of a symmetric positive matrix by Gauss-Jordan elimination.
fn inverse(mut a: Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let n = a.len();
    for c in 0..n {
        let p = 1.0 / a[c][c];
        a[c][c] = 1.0;
        for v in &mut a[c] { *v *= p; }
        let row = a[c].clone();
        for (r, line) in a.iter_mut().enumerate() {
            if r == c { continue; }
            let f = std::mem::take(&mut line[c]);
            if f != 0.0 { for (v, w) in line.iter_mut().zip(&row) { *v -= f * w; } }
        }
    }
    a
}
