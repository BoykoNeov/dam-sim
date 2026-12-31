# The 3D wall model tested on three real dams (31 December 2026)
Button "3D wall on real dams"; details in docs/VALIDATION_V2.md.
- **Stress:** 0.23 MPa off on average at the crown of Monticello Dam, where a published
  analysis runs from -2.8 to +1.4 MPa. The foot is worst: 3.7 against 2.8 MPa.
- **Natural frequencies:** Monticello within 5% of the measured ones, Xiang Hong Dian
  within 9%, Morrow Point 2% and 8% (fine mesh). Only Morrow Point's stiffness
  was not fitted to the measurements by the reports' authors.
- **Corrected for every wall:** the water weighed too much in earthquakes, and the higher
  frequencies were too high. Static results of the wall card are the same as before.
- **Not corrected:** the wall card's rock blocks are too narrow, so it probably shows
  too much movement; the same rock adds 46% to Monticello's crest movement.
- The FMU was not rebuilt.

# The last six labs with usable data are back (31 December 2026)
In the card "Real records", all calculated from downloaded data (data/README.md):
- **Drone survey:** seven or more ground markers bring the height error to 1.7 cm;
  two such maps show a dam's settlement only above about 5 cm.
- **Clear satellite views:** Sentinel-2 passes the middle one of 20 large reservoirs
  every 5 days but sees it clearly only every 13.
- **Quantum gravity meter:** follows rain soaking in within 11 nm/s², shows changes
  of stored water from about 75 mm, and drifted after a restart.
- **Bat boxes:** gable boxes are used 1.4 times as often as their neighbours, but
  type and age hardly help to predict a new place.
- **3D-printed concrete:** 78% of the cast strength where bending pulls the layers
  apart, from 20% to 120% between laboratories.
- **Dam safety steps on record (US)** replaces the made-up standards score: 27% of
  the dams that could kill have a timely inspection, a plan and a sound rating.
- Left out for lack of data: leaks seen by heat camera, swift bricks, flower
  strips, cost of printing.

# Eight more labs back, on published measurements (31 December 2026)
In the card "Real records", all calculated from downloaded data (data/README.md):
- **Trap-and-haul:** young Snake River fish carried past the dams came back 1.6
  (Chinook) and 1.9 (steelhead) times as often as those that swam, in 18 of 20
  years; as adults fewer of them get from Bonneville to McNary Dam.
- **PIT-tag counts:** years differ by more than counting luck, and the past hardly
  predicts the next year.
- **Driftwood jam:** a rule fitted to a 1:30 model predicts a 1:6 model within 24%.
- **Radar rain:** one correction factor makes the radar worse, not better.
- **LC3 concrete:** half the clinker, 89% of the strength after 28 days.
- **People near risky dams (US):** nationwide not poorer or more often from a
  minority than elsewhere in the same state.
- **Soil water from cosmic neutrons:** better than "no change" at 17 of 24 stations.
- **Roman dams:** 22 of 26 gravity dams are thick enough to stand by weight alone.
- Left out for lack of data: sonar fish counts, wood supply of rivers, biochar.

# Thirteen labs back on real records, and a wrong Hoover file replaced (31 December 2026)
- **The bundled Hoover record was not the Reclamation record** it claimed to be:
  generation was 33% off on average, storage 16%, release 25%. It is replaced by
  the real one, and tests now compare the core with the file and the file with
  physics. The Grand Coulee file was checked again and is right.
- **The energy model does much better on the real record:** Hoover's left-out
  years are off by 1.1% (was 8.0%), Hoover's fit used at Grand Coulee by 7.6%
  (was 18.1%). Every lab that uses the Hoover record changes.
- The live-twin scoreboard takes its efficiency from the months before instead of
  a fixed 93%.
- **Thirteen removed labs are back**, now calculated, in the card "Real records:
  does the method beat a simple guess?": echo-state forecast, neural network,
  dynamic modes, Gaussian process with Shapley shares, learning causes, mediation,
  Bayesian optimisation, CMA-ES and differential evolution, reinforcement learning,
  safe operating range, rule checking, feedback loops, software parts list.
- They are fitted to 2015-2021 and judged on 2022-2024. Several lose to a simple
  guess, and the page says so.

# Evaporation that knows the climate, and automatic checks (31 December 2026)
- **Evaporation** now follows a daily heat balance of the lake surface: sunshine,
  humidity, wind, latitude, lake area and depth. It is within 3%, 0% and 13% of
  measurements at Lake Mead and two Florida lakes; the old formula was 32% too low
  at Lake Mead. For the default plant it falls from 1.02 to 0.91 m a year.
- **Four new sliders:** air humidity, mean wind, sunshine and latitude. "Fetch
  climate" fills them in. Saved scenarios without them use the defaults (70%,
  2.5 m/s, 50%, 45 degrees); in the input buffer they are slots 1477-1480.
- The climate-change lab, floating solar, evaporation suppression and the eddy
  covariance lab use the same calculation instead of fixed rates.
- Evaporation has its own evidence score; it was averaged into the structural one.
- `dam_validation2` outputs moved: 135-137 model and 138-140 measured evaporation,
  141-143 sediment.
- **GitHub checks** run on every push: tests, page rebuild, typed-in results and
  three browsers. The documents described these before they existed.
- The Rust tests take 1.5 minutes instead of 13; none was removed.

# The last typed-in results, and three sourced ranges (31 December 2026)
Typed-in outputs fall from 294 to 0; 526 labs remain of 566.
- **Calculated instead of typed:** the split of project-value variance between
  inputs (Sobol), modes of the coupled model (POD), a sandpile, prey equation
  recovery (SINDy), wavelet denoising, a rare-event estimate checked against the
  exact value, trend significance and change point, adaptive time steps, quantile
  mapping on Hoover records, early warning before tipping, decision rules under
  unsure demand, patch count, food-web period, sampling error of a citizens'
  assembly.
- **Removed, nothing calculated them:** 40 labs, among them ancient dams, SBOM,
  zero-knowledge and post-quantum, quantum gravimetry, neural operators, deep
  RL/QAOA, GP+SHAP, standards checker, trap-and-haul, environmental justice, oral
  history, LC3 and printed concrete; and single figures in about 60 other labs.
- **Assumptions that feed a result** are named in the code and called assumed on
  the page.
- **Evaporation:** our formula gives a third less than was measured at Lake Mead.
  The earlier check hid this by assuming 28 C; the lake averages 21.8 C.
- **Sediment and capacity factor** are compared with 211 U.S. reservoirs and 595
  U.S. plants; the old ranges had no source.
- **Unit mistakes fixed:** bedload and waste were 1,000 times too high, the
  surveyed sediment volume a million times.
- The coupling-bus lab claimed that stronger coupling settles more slowly; the
  calculation shows the opposite.
- Output positions moved in the changed labs.

# Sourced oxygen and stress checks, plant and electrical labs (31 December 2026)
Typed-in outputs fall from 360 to 294.
- **Oxygen and stress:** the ranges 5-10 mg/L and 3-8 MPa had no source. The page
  now uses EPA oxygen criteria and Reclamation's allowable stress, and compares
  our arch formula with Reclamation's analysis of Monticello Dam (23% too high).
  Oxygen no longer counts towards the evidence scores.
- **Calculated instead of typed:** hydrogen-cooling loss, the load a transformer
  can carry at normal ageing, spare machines, oil-whirl speed, and overshoot with
  and without a Smith predictor (a simulated control loop).
- **Removed, nothing calculated them:** the labs commissioning tests, gain
  scheduling, generator protection, nappe/seals/abrasion, OPC UA, phase-change
  and PTP/GNSS; and single figures such as corrosion class, bolt tension, sheath
  current, oil film, explosion pressure and shift-roster scores.
- Output positions moved in the changed labs.

# Real price data, and typed-in finance and energy results (31 December 2026)
Typed-in outputs fall from 430 to 360.
- **Hourly prices:** the spot tier follows a profile fitted to German day-ahead
  prices (SMARD.de, 2019, 2021, 2023, 2025) and tested on the four years between.
  Its variation is 0.55 of the mean, was 0.39. The earlier target of 0.8 had no
  source; the real yearly values are 0.41 to 0.76.
- **Every price tier now averages to the price you set.** The time-of-use tariff
  averaged about 5% more, and long steps used the price of a single hour.
- **Merit-order market:** renewable penetration is now the share of yearly demand
  it says it is, wind lasts for about a day instead of six hours, and prices rise
  within each fuel. Price variation 0.18 -> 0.50.
- **Calculated instead of typed:** equity and project returns, break-even tariff,
  the value of heightening in stages, the water market between users, the river
  warming of a reactor, the electricity cost of synthetic fuel.
- **Removed, nothing calculated them:** the labs basin+grid+market, bid/FIDIC,
  bilevel, black start, blended finance, compressed-air storage, refinancing,
  pension/carbon border, smart-contract escrow, plant+transmission; and single
  figures such as fish survival, green-disclosure scores and insurance spreads.
- Output positions moved in the changed labs.

# Typed-in lab numbers, first batch: wall, validation, risk (31 December 2026)
Typed-in outputs fall from 558 to 430. The rest are still marked "†".
- The published-range checks compared typed "model" values (5.2 MPa, 0.74,
  5.8 mg/L), so they could not fail. They now read one simulated year of the
  plant.
- **Known gap found this way:** the hourly price varies by 0.24 of its mean (0.39 in
  the most detailed price tier), against about 0.8 at real hubs. Results that
  depend on price peaks, such as storage and peaking revenue, are likely too low.
- Oxygen (6.9 mg/L) and highest stress (3.1 MPa) are inside the published ranges.
- Removed because nothing calculated them: the labs FMEA, FRAM, golden
  regression, model trust and safety case; the Lake Mead replay, failure-wave,
  drought-return, tier-weight and treaty figures; modal damping and damage index,
  GPU speed-up, flushing, fish survival, fault ride-through, and similar outputs.
- The assumptions other results use are named in the source and called
  "assumed" on the page, for example the critical gradient, the evacuation
  road capacity and the prior failure probability. `audit-labs.mjs` lists them.
- Counts of cases, checks and solves come from the data. The friction lab stops
  when the slip settles instead of after six rounds.
- The desert evaporation and reservoir depth checks use the simulator's own
  functions.
- `audit-labs.mjs` no longer marks four calculated earthquake results of the
  wall, or two calculated turbine efficiencies, as typed in.
- Lab output positions changed for several `dam_*` functions; code that reads
  them by index must be checked against `crates/dam-core/src/wasm.rs`.

Not changed: many outputs respond to inputs through hand-chosen coefficients,
for example warning-message compliance. The audit does not detect those.

Verification: 153 reference tests, 976 WASM, 516 UI and 1,163 DOM checks.

# Background 3D solves (30 December 2026)
- The 3D wall, all its analysis cards and the small 3D FEM lab now solve in
  background threads, so the page stays usable while they run. Results are the
  same as before. Up to two solves run at once; a card runs its analyses in
  the order they were pressed.
- Without browser support for workers, solves run on the page as before.
- "Play time history" and the seismic chart on the 3D wall card never showed
  anything, because the page read the length of the series from the wrong
  place. Both work now.
- A failed solve shows a message on its card.

Verification: 1,167 DOM checks; other counts unchanged.

# Lab audit (30 December 2026)
All 588 lab functions were run on varied inputs to find outputs that never
change.
- About 50 labs that returned typed-in results now calculate them: mesh
  refinement, solver iterations, contact, pore pressure, fragility, seismic
  hazard, stochastic operation, water pressure in earthquakes, reservoir
  through-flow, validation summary, sensitivity shares and others.
- 558 outputs are still typed-in numbers. The page marks each with "†".
  `scripts/audit-labs.mjs` finds them and writes the list into `web/app.js`;
  `--check` fails if the list is out of date.
- The MPC lab counts the days on which the environmental flow is met.
- The 3D wall no longer crashes at some dam heights.
- The natural frequency of the dam in "Modal analysis" was about ten times
  too low. It now follows Fenves & Chopra.
- The model's April-September flow share is 0.55, not 0.67: the check used a
  different season from the simulator. Scaling plants by a common factor
  makes the validation error worse (4.8 % against 3.9 %), not better.
- "Architecture studio" showed another function's numbers; it now runs its own lab.
- 26 exports that only stated project facts (test counts, speed-ups, file
  counts) are removed. The page measures size, timing and accessibility live.
- The last lab cards follow the 3D-wall sliders.

Verification: 152 reference tests, 981 WASM, 516 UI and 1,164 DOM checks.

# Correction release after v3.0.0 (30 December 2026)
Physics
- 3D wall: thermal strain, uplift, added mass, massless rock and modal
  vectors corrected; principal stresses use the closed form. Results change.
- Gravity section: lever arms and uplift in the stability checks; plane-strain
  out-of-plane stress in the 2D FEM; one-directional Newmark sliding.
- Water: spill and outflow limited by available storage; dam-break solver
  stays balanced over uneven ground and reports event-peak depth; water-hammer
  opening and surge; Muskingum sub-reaches; sediment enters only by the river.
- Plant: governor anti-windup, unit start costs, construction interest,
  load-flow Newton step.
- Ageing, construction, sedimentation and climate series fill all display
  samples (they had zero gaps for horizons shorter than 120 steps).
- The water-swing calibration uses about a third of the 3D solves for the same fit.

Page
- 409 lab inputs that the core reads were never sent by the page, so those
  labs ran on zeros and ignored their sliders. All are now sent.
- Repeated ids, functions and default inputs that disabled labs are removed.
- Cards are grouped in tabs with search, favourites and a remembered tab;
  charts have axes, units, legends and hover values; new valley section; the
  3D valley no longer hides the dam and water no longer crosses it.
- Labs run when first seen, so the page opens at once. The offline worker
  prefers the network and drops old caches.

Known limits at that point: many frontier labs returned constants and
`env_compliance_mpc` was fixed at 1.0 (see above); the 3D-wall figures in older notes
predate this release. The FMU must be rebuilt from this source.
Verification: 148 reference tests, 1 unit test and 2 FMU tests; 981 WASM,
542 UI and 1,164 DOM checks.

# Release Notes — v3.0.0 (30 December 2026)
Milestone consolidation release.
Verification: 142 Rust tests, 969 WASM checks, 542 UI checks,
659 DOM smoke checks, 616 exports, 89-field ABI schema.

# Release Notes — v2.9.0 (30 December 2026)
v2.9 frontier.
Verification: 141 Rust tests, 969 WASM checks, 521 UI checks,
659 DOM smoke checks, 606 exports, 89-field ABI schema.

# Release Notes — v2.8.0 (30 December 2026)
v2.8 frontier: Glen monthly, hex20 viewer, GMG pc4, contact
damage, Biot live, hazard risk, MPC ops, worker exec, bundle
slimming, i18n extraction.
Verification: 140 Rust tests, 969 WASM checks, 500 UI checks,
659 DOM smoke checks, 596 exports, 89-field ABI schema.

# Release Notes — v2.7.0 (30 December 2026)
Frontier after depth: Glen Canyon site, hex20 assembly, GMG
prototype, contact penalty, Biot unified, hazard integration,
MPC stochastic, worker pool, bundle audit, a11y/i18n.
Verification: 139 Rust tests, 969 WASM checks, 479 UI checks,
659 DOM smoke checks, 586 exports, 89-field ABI schema.

# Release Notes — v2.6.0 (30 December 2026)
Depth frontier: hex20 wall, GMG solver, Saltelli real solves,
contact geometry, Biot transient, fragility logic tree,
MPC+price, validation v3, threads benchmark, Pages hardening.
Verification: 138 Rust tests, 968 WASM checks, 458 UI checks,
659 DOM smoke checks, 576 exports, 89-field ABI schema.

# Release Notes — v2.5.0 (30 December 2026)
Publish frontier: GitHub-ready repository, hex20 multi-element,
GMG wall estimate, Saltelli Sobol, contact mesh, Biot wall,
fragility 30, MPC operations, validation report v2, SIMD
benchmark.
Verification: 137 Rust tests, 966 WASM checks, 437 UI checks,
659 DOM smoke checks, 566 exports, 89-field ABI schema.

# Release Notes — v2.4.0 (30 December 2026)
Real-solver frontier: hex20 element, geometric multigrid
V-cycle, calibration guard, independent Python FEM cross-check,
augmented-Lagrangian contact, Biot coupling, seismic fragility,
joint optimisation, Sobol UQ, release data.
Verification: 136 Rust tests, 964 WASM checks, 415 UI checks,
659 DOM smoke checks, 556 exports, 89-field ABI schema.

# Release Notes — v2.3.0 (30 December 2026)
Twin frontier: water-swing calibration, hex20 estimate, GMG
estimate, external comparison, CFD-lite, inundation, robust
optimisation, EnKF twin, multi-language report, plugin API v2.
Verification: 135 Rust tests, 961 WASM checks, 393 UI checks,
659 DOM smoke checks, 546 exports, 89-field ABI schema.

# Release Notes — v2.2.0 (30 December 2026)
Calibration frontier: thermal calibration, deck verification,
hex20 benchmark, AMG preconditioner, reservoir field, vibration
coupling, 3D cascade, sensor CSV inverse, expert report,
accessibility audit/fixes.
Verification: 134 Rust tests, 959 WASM checks, 371 UI checks,
659 DOM smoke checks, 536 exports, 88-field ABI schema.

# Release Notes — v2.1.0 (30 December 2026)
Integration frontier: live 3D coupling, graded mesh, deflation
preconditioner, Hoover pendulum fit, transient THM PDE, spillway
coupling, runner Campbell, plant dashboard, story mode,
performance pack.
Verification: 133 Rust tests, 956 WASM checks, 348 UI checks,
659 DOM smoke checks, 526 exports, 87-field ABI schema.

# Release Notes — v2.0.0 (30 December 2026)
Quality & coupling: Richardson convergence, block-Jacobi solver,
Hoover seasonal validation, frictional contact, direct vs modal
time-history, CFD coupling, foundation treatment, rehabilitation,
climate cycles, CalculiX deck export.
Verification: 132 Rust tests, 953 WASM checks, 326 UI checks,
659 DOM smoke checks, 516 exports, 85-field ABI schema.

# Release Notes — v1.9.0 (30 December 2026)
Beyond 3D: unified-solver feed, Hoover/Coulee presets, WebGPU
readiness, plasticity, overtopping, internal erosion, compound
hazard, shape optimisation, STL/VTK export, benchmark certificate.
Gravity-wall double-curvature geometry bug fixed.
Verification: 131 Rust tests, 950 WASM checks, 304 UI checks,
659 DOM smoke checks, 506 exports, 84-field ABI schema.

# Release Notes — v1.8.0 (30 December 2026)
3D interaction frontier: nonlinear contact iteration, record-suite
fragility, transient THM, acoustic FSI, construction sequence,
inverse identification, fracture, valley coupling, UQ
sensitivities, sensor placement twin.
Verification: 130 Rust tests, 947 WASM checks, 282 UI checks,
659 DOM smoke checks, 496 exports, 83-field ABI schema.

# Release Notes — v1.7.0 (30 December 2026)
Rock mass + fault + time-history seismic for the 3D wall: meshed
foundation/abutment rock, fault-plane weakened band with slip
estimate, modal Ritz dynamics (synthetic accelerogram, added water
mass, damping control), peak response/residual damage, rock
rendering, time-history chart and mesh playback.
Verification: 129 Rust tests, 943 headless WASM checks, 260 UI
checks, 659 DOM smoke checks, 486 exports, 79-field ABI schema.

# Release Notes — v1.6.0 (30 December 2026)
Detailed 3D dam wall: parametric double-curvature arch/gravity/
arch-gravity geometry in a V/U valley, hex8 FEM (884-4,158 nodes),
hydrostatic, self-weight, seepage pore-pressure field with drains,
thermal eigenstrain, pseudo-static seismic + Westergaard, ice,
sediment, contraction joints, creep, secant tensile damage, spring
foundation/abutments, arch load share, uplift, Rayleigh first
frequency. WebGL viewer: per-node field colouring, deformed shape,
height slice, wireframe, orbit/zoom/pinch, fill+quake animation,
2D fallback. Default crown 60.6 mm mesh-converged.
Verification: 128 Rust tests, 939 headless WASM checks, 254 UI
checks, 659 DOM smoke checks, 486 exports, 70-field ABI schema.

# Release Notes — v1.5.0 (30 December 2026)
Transfer & operations frontier: Grand Coulee monthly dataset
2015-2024 (USBR RISE, provisional; end-of-month elevation, derived
release, five bad volume months excluded) with Hoover parameter
transfer MAPE 18.1% vs 4.4% fitted; SMC state-space calibration;
graded literature evidence; twin-vs-legacy differentiation agreement;
live-twin skill scoreboard; Colorado cascade; spatial live coupling;
robust decision + sensor VOI; classroom scoring; plugin contract +
offline sync. Verification: 127 Rust tests, 934 headless WASM
checks, 244 UI checks, 659 DOM smoke checks, 485 WASM exports,
56-field ABI schema. Known limits: transfer penalty is real and
unexplained beyond pumping/net effects; classroom cohort simulated;
multi-user presence and store signing remain follow-ups.

# Release Notes — v1.4.0 (30 December 2026)
Evidence & execution frontier: real Hoover/Lake Mead monthly dataset
2015-2024 (USBR RISE, provisional) with holdout calibration
(test MAPE 8.0%), joint identifiability calibration, passport
evidence packs, forward-mode autodiff unified twin + gradient
optimisation, native FMI 3 master executing generated FMU, hardened
live connectors, browser certification CI, worker-pool performance,
EN/ES/BG critical flows, SBOM + reproducible build + update manifest.
Verification: 120 Rust tests, 924 headless WASM checks, 223 UI
checks, 659 DOM smoke checks, 475 WASM exports, 47-field ABI schema.
Known limits: autodiff is a differentiable twin, not the legacy
solver; FMU master imports stored-entry zips, FMI subset; ENTSO-E
status-check only; signing conditional on certificates; full ES/BG
extraction and on-device QA still open.

# Release Notes — v1.0.0 (30 December 2026)
Rust core -> WebAssembly, single-file web view (699 KiB),
Windows/macOS/Linux/Android browsers, portable zip, Tauri scaffold.
8 subsystems x 4 fidelity tiers, unified solver, 72 toggleable
submodels, hundreds of labs, real-world validation vs 7 plants.
Verification: Rust tests, headless WASM/UI/DOM checks (see README).
Known limits: reduced-order labs; ecology/market/governance
unvalidated; monthly series validation partial (seasonal patterns).


# Release Notes — v1.3.0 (30 December 2026)
Credibility & co-simulation frontier: 158-entry passport, typed
dimensional safety, generated ABI schema, Bayesian calibration with
discrepancy, EnKF assimilation, coupled adjoint + unified sensitivities,
reverse stress testing, adaptive multiresolution co-simulation,
external co-simulation/FMI 3.0/replay capsules, portfolio twin and
assurance case. Verification: 113 Rust tests, 919 headless WASM checks,
199 UI checks, 659 DOM smoke checks, 470 WASM exports.
Known limits: passport grades disclose 24 unvalidated entries; demo
calibration series is synthetic; full-solver sensitivities are scaled
differences, not autodiff; browser does not execute native FMUs;
device/browser features still need Boyko's device QA.
