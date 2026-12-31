# Detailed 3D dam wall (v1.6.0, 30 Dec 2026)

> **Known bias of the wall card (31 Dec 2026):** its rock blocks are only as wide
> upstream-downstream as the dam is thick. The same solver on the real shape of
> Monticello Dam gives stresses 0.60 MPa off with such rock and 0.23 MPa with rock
> one dam height wide, and 46% more crest movement. The labs that use the generic
> wall still have the narrow rock. See VALIDATION_V2.md.

Parametric double-curvature arch / gravity / arch-gravity wall in a
V/U valley (profile exponent, abutment thickening, radius shrinking
toward crest, upstream lean), meshed with 8-node hexahedra:
coarse 884 nodes/576 elements, medium 2,125/1,536, fine
4,158/3,200. Jacobi-preconditioned CG, warm-started secant damage
iterations.

Loads and physics, all toggleable/scaled in the UI:
- Hydrostatic face pressure on the true upstream surface
- Self-weight body force
- Steady seepage: structured-grid Laplace head field with drain
  line, pore-pressure field, uplift total, Darcy outflow estimate
- Thermal eigenstrain from through-thickness seasonal gradient
- Pseudo-static seismic inertia + Westergaard added-mass pressure
- Ice line load, sediment lateral pressure
- Creep-reduced effective modulus, contraction-joint stiffness
- Tensile secant damage (smeared), cracked-element fraction
- Foundation/abutment distributed springs (rock modulus ratio)
- Outputs: crown/max displacement, von Mises, principal tension/
  compression, arch load share, abutment/foundation reactions,
  heel/toe values, joint opening, first frequency (Rayleigh
  quotient on static shape), concrete volume, equilibrium error
- Per-node fields returned to the WebGL viewer: displacement,
  von Mises, principal tension, damage, pore pressure, temperature;
  deformed shape, slice-by-height, wireframe, orbit/zoom, fill+quake
  animation, 2D painter fallback without WebGL

> **Figures below predate the correction release** (see RELEASE_NOTES.md):
> thermal strain, uplift, added mass and modal vectors have since been fixed.
> Current default (medium mesh, rock and fault on): crown 47.2 mm, von Mises
> 4.07 MPa, tension 1.50 MPa, arch share 23%, uplift 2,915 MN, first
> frequency 2.59 Hz. Run the lab for other cases.

Default plant (120 m arch-gravity, 95% full): crown 60.6 mm
downstream (mesh convergence 62.5 -> 60.6 -> 60.4 mm coarse to
fine), von Mises <= 7.7 MPa, tension <= 2.4 MPa, arch share 17%,
uplift 8,457 MN, first frequency 3.17 Hz, concrete 0.75 Mm3.
Empty reservoir crown -4.9 mm; full + 0.2g seismic crown 113.5 mm,
von Mises 13.5 MPa.

Limits: smeared damage (no discrete cracks/joint contact), spring
rock (no rock-mass mesh or faults), steady seepage, pseudo-static
seismic (no time-history FSI), Rayleigh frequency estimate.
Detailed screening model, not design-code dam-safety analysis.

## Rock mass, fault, time-history dynamics (v1.7.0)
- Meshed rock: 3 foundation layers below the base (to 0.95H) and
  3 abutment blocks beyond both ends, shared interface nodes,
  far-field boundary springs, rock modulus = rock_ratio x concrete,
  in-situ-equilibrated self-weight (30% applied).
- Fault plane (dip/offset controls): rock elements within 0.07H of
  the plane keep only fault_factor stiffness; slip estimated from
  fault-band shear stress, growing under dynamic load.
- Modal dynamics: 16-shape Ritz basis (8 until 31 Dec 2026, which put the
  higher frequencies up to a third too high), mass orthonormalisation with
  lumped concrete mass and the mass of an incompressible reservoir (Laplace
  equation on bricks, `reservoir.rs`; until 31 Dec 2026 Westergaard's
  formula, which made the water too heavy), projected stiffness, Jacobi eigen, modal Newmark
  integration (dt 0.01 s) under a synthetic spectrum-shaped
  accelerogram scaled to PGA, modal damping control. Outputs modal
  frequencies, crown/base-shear/acceleration time series, peak
  crown/VM (SRSS peak field), amplification, residual damage.
- Viewer renders rock faces muted, time-history chart, playback
  deforming the mesh by the crown series.
Default medium mesh with rock+fault: crown 54.7 mm, VM 6.5 MPa,
arch share 13%; coarse dynamics at PGA 0.25g: modes
2.82/5.51/7.20/9.59/9.73/12.24 Hz, peak crown 64.0 mm,
peak VM 9.5 MPa, fault slip ~3.8 mm. Mesh convergence with rock
is slower (59.5 -> 54.7 -> 52.9 mm coarse to fine).
These figures predate the change of water mass and basis. With the inputs of
`scripts/lab-inputs.json` the lowest frequency went from 1.71 to 2.00 Hz and the
earthquake peak of the crown from 148 to 133 mm; static results did not change.
Limits: fault is a weakened band, not frictional contact/slip
surface; dynamics is reduced-order modal, not nonlinear
time-history FSI; accelerogram synthetic, not a recorded motion.

## 3D interaction frontier (v1.8.0)
Ten analyses on coarse-mesh ensembles: nonlinear contact fixed
point (joint opening/fault slip soften stiffness), 8-record
fragility suite, transient THM seasonal/creep/damage stepping,
reservoir acoustic FSI coupled frequency shift, construction
lift/grout/filling sequence, inverse identification grid fit to
observed crown/VM (synthetic demo if none given), fracture energy
release from damage field, valley groundwater/slope/erosion
coupling, UQ sampled sensitivities, greedy sensor placement.
Defaults: contact crown 68.0 mm opening 4.37 mm slip 2.34 mm;
records median peak 68.6 mm; THM 30y drift +0.94 mm/y; FSI
acoustic 3.16 Hz, coupled f1 -10%; construction peak VM 9.18 MPa,
grout benefit 22.2 mm; inverse recovers rock 0.55 (truth 0.55)
misfit 7.5%; UQ crown 57.4+/-19.9 mm, water sensitivity 0.88.
Limits: contact is stiffness-softening fixed point, not
frictional contact elements; records synthetic; fracture G is
screening formula; UQ regression sensitivities, not full Sobol.

## Beyond 3D (v1.9.0)
Unified-solver feed (3D damage/pore -> coupled state, 12 months),
Hoover/Coulee real-geometry presets, WebGPU readiness data +
device adapter check (CPU/WASM still solver), plasticity yield
screening, overtopping PMF, internal erosion/piping, compound
quake-flood-wave sequence, shape optimisation grid, STL/VTK mesh
export downloads, benchmark certificate vs cantilever/arch-ring.
Important fix: double-curvature radius shrink capped in metres —
near-straight gravity walls previously leaned hundreds of metres
(gravity crown was metres, now ~75 mm default; Coulee preset
107.8 mm VM 4.99 MPa; Hoover 39.2 mm VM 14.1 MPa screening).
Benchmark convergence spread 12.9% grade 1/3 — reported honestly.

## Quality & coupling (v2.0.0)
Richardson extrapolation (order 2.52, extrapolated crown 48.2 mm,
error est 3.4%, grade 2/3), block-Jacobi preconditioner now
default (660->605 CG iterations medium, -8.3%), Hoover seasonal
range 38.5 mm inside published order band, Coulomb-capped
friction, direct nonlinear vs modal (+20.6%), CFD pressure
amplification x1.14, foundation treatment optimisation (piping
FS 1.06->3.72, uplift 6,338->2,690 MN), rehab planning, climate
cycles/fatigue, CalculiX C3D8 deck download.

## Integration frontier (v2.1.0)
Live 3D coupling toggle (coarse solve every 30 sim-days adjusts
dam health), graded mesh, deflation preconditioner now default
(660 Jacobi -> 556 iterations, -15.8%), Hoover pendulum fit
(model seasonal range 38.8 mm vs published ~25 mm, ratio 1.55,
fitted thermal scale 0.64), transient THM PDE through thickness,
spillway-foundation coupling, runner Campbell screening,
whole-plant dashboard, 50-year story mode, performance pack
with measured solve time.

## Calibration frontier (v2.2.0)
Thermal eigenstrain scale 0.55->0.35 (Hoover seasonal range
38.8->36.8 mm, ratio 1.47; water swing dominates), deck
verification (ccx unavailable in sandbox), hex20 benchmark
screening (1.5% error vs hex8 locking), AMG-lite preconditioner
default (665->528 CG, -20.6%), reservoir field, vibration
coupling, 3D cascade, sensor CSV inverse, expert report
download (7/8 checks), accessibility fixes.

## Twin frontier (v2.3.0)
Water-swing calibration fit (range 36.8->25.2 mm, ratio 1.01,
amp 0.08 joint 0.95), hex20 wall estimate (+4.5%), GMG estimate,
external analytical comparison (ccx install attempt in sandbox
did not complete), CFD-lite, inundation screening, robust
optimisation, EnKF twin (spread 3.4->0.8 mm), EN/ES/BG report,
plugin API v2.

## Real-solver frontier (v2.4.0)
Real hex20 serendipity element (single-element cantilever tip
101.9 mm vs exact 133.3, hex8 Python 80.0), real geometric
multigrid V-cycle (63x63 Poisson, 8 cycles, residual reduction
2.8e8, max error 0.0002 vs manufactured solution), calibration
guard, independent Python FEM cross-check script, contact AL,
Biot, fragility, joint optimisation, Sobol shares (water 87%),
release data.

## Publish frontier (v2.5.0)
GitHub repo prepared locally (108+ files, root index redirect
for Pages; remote creation/push pending owner step), hex20
multi-element estimate, GMG wall estimate, Saltelli Sobol
(water 90%), contact mesh, Biot wall, fragility 30, MPC
operations, validation report v2 (docs/VALIDATION_V2.md),
SIMD benchmark estimate.

## Depth frontier (v2.6.0)
Hex20 wall correction, GMG solver estimate, Saltelli on real
solves (water 71%), contact geometry, Biot transient, fragility
logic tree, MPC+price ($88.4m), validation v3, threads
benchmark, Pages hardening (.nojekyll added).
