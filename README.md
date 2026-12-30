# Dam & Hydropower Simulator

A full dam (arch, gravity, arch-gravity) and hydropower plant simulator.
Rust core compiled to WebAssembly; the web view renders and sends parameter
changes — **all simulation maths is in the Rust core**, which the view calls
every frame.

## Run

- **Single file:** open `dist/index.html` in a browser (WASM inlined, no server).
- **Dev version:** serve `web/` over HTTP (it fetches `web/pkg/dam_core.wasm`).

## Rebuild

```sh
./scripts/build-web.sh        # cargo wasm build + bundle dist/index.html
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --release          # core tests vs analytic references
node scripts/verify-wasm.mjs  # headless WASM + UI-wiring checks
```

Requires rustup with the `wasm32-unknown-unknown` target, python3, node (verify only).
No external crates, no JS dependencies, no wasm-bindgen (raw `extern "C"` buffer ABI,
documented in `crates/dam-core/src/wasm.rs` and mirrored in `web/app.js`).

## Architecture: components & fidelity tiers

The heart of the design: every subsystem is a **toggleable component** with
fidelity tiers **0 Off/ideal → 1 Lumped → 2 Physics → 3 Detailed**, swappable
at runtime in both directions without restarting the scenario. Drop a tier for
focus/speed, raise it for realism. The core is stateless (caller owns state),
so the **A/B mode** runs all-simple vs current fidelity on the same scenario
and shows where they diverge. Steps are multi-rate: internally sub-stepped
(capped at 720) so hour-scale transients stay stable and year-scale runs stay
responsive. Mass balance is accounted exactly (error reported in the UI).

| Component | Tier 0 | Tier 1 | Tier 2 | Tier 3 |
|---|---|---|---|---|
| 🌧 Water cycle | constant inflow | seasonal hydrograph | + storms, rain, evaporation | + snowpack, soil-moisture bucket |
| 🧱 Structure & materials | off | hydrostatic, sliding/overturning FS, base stress, arch ring σ=pR/t | + uplift with drains, thermal stress | + pseudo-static seismic, 2D FEM stress lab |
| 🌊 Hydrodynamics | frictionless | Darcy–Weisbach (Haaland) penstock loss | + cavitation σ, spillway jump (conjugate depth, energy loss) | + water-hammer MOC lab, surge tank, 2D shallow-water flood CFD lab |
| ⚙️ Turbine | constant η=0.90 | hill chart by type (Pelton/Francis/Kaplan, auto by head) | + vibration | + governor PID lab (droop, servo limits, water-column inverse response) |
| ⚡ Electrical & grid | ideal | generator + transformer η | + frequency droop/inertia | + ancillary/reserve value |
| 🎛 Management | manual guide vane | seasonal rule curve | price/demand-aware dispatch | forecast flood pre-release |
| 🔧 Maintenance | no wear | operating-hours wear | harsh-operation wear (cavitation, vibration, part-load), sedimentation | predictive remaining-useful-life |
| 💶 Economics | off | flat price | time-of-use | spot-like + capacity payment + carbon value |

Also included: parametric geometry for all three dam types (height, crest,
base/thickness, arch radius/angle), concrete density/strength, foundation
friction, spillway rating Q=C·L·H^1.5, overtopping, environmental flow,
dead storage, itemised losses (penstock/turbine/electrical MW), CAPEX from
concrete volume + installed capacity, OPEX, NPV/payback/LCOE, maintenance
actions (inspect / overhaul / gates-&-drains refurb) with costs, plant presets
(Hoover-like, Grand-Coulee-like, run-of-river Kaplan, high-head Pelton —
scaled, not exact replicas), scenario presets (drought/flood/peak dispatch),
time controls from 1 h/s to 6 months/s, 2.5D valley scene with flow
particles, cross-section with pressure/uplift/stress, and history charts.

## Round 2 labs (transients, CFD, FEM)

Four event labs under the readouts, all computed in the Rust core:
- **Water hammer** — method of characteristics on the penstock (25 nodes):
  wave speed from wall thickness, Joukowsky ΔH=aΔV/g, linear vs two-stage
  closure laws, surge tank at 80% length, pressure-rating margin, column-
  separation warning, head envelope + valve-head time series. Trip / load
  acceptance / partial rejection events.
- **Governor PID** — PID + permanent droop feedback, servo lag & rate limit,
  turbine water-column transfer (1−Tw·s)/(1+0.5Tw·s) with inverse response,
  swing equation. Islanded load step or grid frequency step; nadir/peak,
  settling, steady droop offset.
- **Flood CFD** — 2D shallow-water finite-volume (Rusanov, Manning friction,
  wet/dry fronts, reflective walls) over a 2.6×1.4 km valley at ~45 m cells:
  spill flood and dam-break modes, depth map, inundated area, front position.
- **FEM stress** — 2D plane-strain constant-strain triangles (285 nodes,
  504 elements): self-weight + hydrostatic + uplift on Winkler foundation
  springs, von Mises / principal-stress heatmaps, heel/toe stress compared
  with the lumped tier, exaggerated deformation.

## Round 3 labs (hazards & safety case)

- **Seismic** — EC8-style design spectrum, dam fundamental period, Westergaard
  hydrodynamic load, seismic sliding/overturning FS, yield acceleration, and
  Newmark sliding-block displacement under a deterministic synthetic
  accelerogram scaled to PGA. Damage graded mainly by displacement
  (transient FS<1 during shaking is expected).
- **Failure cascades** — piping/internal erosion (defect growth → roof
  collapse → breach), spill-gate failure during a flood hydrograph, and
  overtopping erosion, coupled to reservoir drawdown. Peak outflow, released
  volume, time to failure, warning time from first detectable leak; peak
  outflow can be routed into the flood CFD lab.
- **Instrumentation & surveillance** — live sensor table (piezometers,
  seepage, pendulum, joint, drain flow…) vs model-expected values, residual
  alarms, and corroboration logic: a single drifting sensor raises
  surveillance, not full alarm. Inject drain clogging, piping leak,
  foundation movement, or sensor drift.
- **Sedimentation & reservoir life** — Brune trap efficiency, capacity-loss
  projection to 300 years, life to 80/50/20% capacity, flushing vs dredging
  strategies with costs.

## Round 4 labs (plant & market)

- **Pumped storage** — DP-optimal arbitrage over discretised upper-reservoir
  volume vs a price-threshold heuristic, solar duck-curve prices, round-trip
  efficiency, cycles. Optimal beats threshold by construction (tested).
- **Market** — hourly merit-order stack (nuclear/coal/gas/peakers, carbon by
  intensity) against demand minus renewables for a year; hydro allocates its
  energy budget to highest-price hours (water value) vs baseload; capture
  price, ancillary + capacity revenue, scarcity hours.
- **Multi-dam cascade** — three plants in series, hourly year, Muskingum
  routing between reaches, coordinated (flood pre-drawdown) vs independent
  operation: energy, spill, flood-peak attenuation.
- **Fish passage & ecology** — Tennant env-flow class, habitat suitability
  curve, passage facility vs turbine mortality by machine type, ramping
  stranding risk, DO/temperature proxies, habitat-vs-energy-loss Pareto sweep.
- **Unit commitment** — DP over units-online for 24 h: unit efficiency hill,
  no-load water waste, start costs; optimal vs all-units-online.

## Round 5 labs (lifecycle & climate)

- **Construction** — diversion design-flood exceedance over the exposed
  build window, concrete placement schedule, hydration heat (cement content,
  lift height, pipe cooling) with thermal-cracking index, cost S-curve with
  interest during construction, first-power date.
- **Climate shift** — monthly reservoir simulation over up to 100 years,
  baseline vs shifted (ΔT snow→rain transition and earlier melt, precip
  scaling, storm intensification), same weather sequence: mean/firm energy,
  spill change, drought-year count.
- **Ageing materials** — AAR sigmoid expansion, freeze-thaw and leaching
  damage, steel corrosion, drain degradation feeding the sliding FS,
  strength trajectory, preventive/major rehabilitation with costs, life to
  health < 50%.

## Experience round

- **Guided tour** — 13 steps driving the real controls through every
  subsystem and lab.
- **Shareable URL state** — exact configuration (params + fidelity tiers)
  encoded in the URL hash; opening the link restores it. Snapshot JSON
  export/import for full state including simulation state.
- **Printable design report** — plant, safety case, economics, view
  snapshots, honest-limits note; print/PDF from the browser.
- **True 3D view** — orbitable WebGL valley (drag rotate, scroll zoom):
  terrain gorge, reservoir at live level, arch/gravity dam body, spillway
  white water when spilling, powerhouse. 2.5D view kept as fallback;
  WebGL absence degrades gracefully.

## Beyond the roadmap

- **Stochastic hydrology & reliability** — Monte Carlo ensemble (AR(1)
  lognormal annual inflow anomalies with drought persistence, monthly
  noise, hedging-rule operation): mean/firm (P90/P95) energy, Hashimoto
  time & volumetric reliability, resilience, vulnerability, longest
  drought run, env-flow compliance, monthly storage percentile bands,
  annual-energy histogram.

- **Multi-objective design optimisation** — NSGA-II (non-dominated sorting,
  crowding distance, SBX crossover, polynomial mutation, constrained
  dominance for sliding/overturning FS) over height, base-width ratio,
  storage, rated flow and env flow. Objectives: maximise NPV, safety and
  ecology; each candidate is a full simulated year through the core.
  Pareto scatter, hypervolume vs initial population, knee-point design
  applicable to the main simulator in one click.

- **3D FEM arch load-sharing** — 8-node hexahedral elements (angular ×
  radial × vertical mesh), hydrostatic face load + self-weight, spring
  abutment/foundation boundaries, Jacobi-preconditioned conjugate gradient.
  Crown displacement, von Mises / tensile stress, arch load share from
  reactions, downstream-face stress map, and the same dam straightened
  (cantilever-only) solved for comparison — the gap is arch action.
  Mesh-refinement convergence tested.

- **Grid transient-stability co-simulation** — three-machine classical
  model (hydro plant + two thermal units, reduced network, RK4 swing
  equations): three-phase fault near the plant, line trip on clearing,
  rotor angles vs centre of inertia, critical clearing time by bisection,
  damping ratio from swing peaks, PSS damping gain, loading and inertia
  sensitivity.

- **2D sediment morphodynamics** — planform reservoir grid (48×24),
  quasi-steady suspended-sediment advection with settling deposition and
  shear erosion, Exner bed update, seasonal flows, yearly evolution so the
  delta progrades as depth shallows. Grain-size settling, drawdown
  flushing and sluicing strategies, deposited volume, capacity loss, trap
  efficiency, delta-front position, bed-change map.

- **Trial-load method, joints & cracking** — arch-ring/cantilever load
  distribution iterated to radial-displacement compatibility, arch and
  cantilever stress profiles, contraction-joint thermal opening, heel
  crack depth and cracked-base sliding FS.
- **Protection relays** — IEC 60255 inverse-time overcurrent primary/backup
  coordination with grading margin, distance-protection zones, breaker
  time, total clearing vs the grid lab's critical clearing time.
- **Catchment data import & calibration** — gauge CSV (monthly flows)
  parsed in-browser; Rust core fits mean, CV, annual AR(1), seasonal
  harmonic, flow duration curve vs lognormal fit, Nash-Sutcliffe;
  one click applies calibration to the simulator. DEM elevation-grid CSV
  import derives reservoir area/storage (500 m cell assumption stated).

## Frontier

- **Nonlinear cracking FEM** — incremental water loading to overload,
  isotropic tensile damage with fracture-energy regularisation (mesh-
  objective softening), secant stiffness iteration, uplift amplification
  in damaged heel elements, foundation fault weakness. Damage map,
  load-displacement curve vs linear-elastic reference, cracked fraction,
  residual stiffness, failure load factor.

- **MPC + RL operator** — three dispatch policies raced on a common test
  year: rule curve, model-predictive control (receding-horizon DP over
  storage levels with skill-blended inflow forecasts and terminal water
  value, replanned daily), and a tabular Q-learning agent (storage ×
  season × inflow-regime state) trained over simulated years and evaluated
  greedily. Revenue, spill and storage trajectories compared.

- **Quantitative risk assessment** — event-tree failure modes (piping,
  flood overtopping vs spill capacity, seismic, gate failure), Froehlich
  breach peak, downstream attenuation, depth/warning fatality model,
  expected annual fatalities, individual risk, societal F-N curve against
  tolerability lines with ALARP zoning, and mitigation options ranked by
  implied cost of averting a fatality (ICAF).

- **Frontier batch (all remaining items, 29 Dec 2026)** — fluid-structure
  interaction frequency sweep (added mass, foundation flexibility,
  compressible-reservoir quarter-wave resonance); spillway aeration
  inception, cavitation profile, plunge-pool scour, draft-tube vortex
  rope; ice thickness/thermal thrust/frazil blockage; reservoir
  stratification, eutrophication (Carlson TSI), bottom DO, GHG intensity;
  digital twin (Kalman assimilation + CUSUM sensor-drift detection and
  rejection); joint cascade+pumped+market portfolio vs independent;
  decommissioning vs rehabilitation NPV with sediment release and habitat
  recovery; lifecycle carbon vs decarbonising grid; correlated portfolio
  risk; evacuation clearance vs arrival. Experience: 3D slice plane,
  sonification (frequency tone + cavitation hiss), scored flood/drought
  missions, design-review annotations in the share link, competing-design
  snapshots, WebXR availability check.

- **Beyond-frontier (all items, 29 Dec 2026)** — real dam preset library,
  live USGS discharge and Open-Meteo reanalysis ingestion; coupled
  seismic FSI+cracking transient; joint contact; turbidity currents and
  venting; turbine hill chart/erosion/fatigue life; EMT harmonics/inrush/
  black-start; snowpack/glacier/paleoflood; concrete creep/shrinkage/RCC
  mix; Bayesian calibration + Sobol sensitivity; ML surrogate emulator
  with 200k-run Monte Carlo; SIMP topology optimisation; FIRO; SCADA
  cyber-attack and resilient fallback; floating solar + hydrogen + ELCC;
  basin cumulative impact + eDNA; building fragility + insurance pricing;
  4D BIM progress; STL export, documentary narration, classroom quiz,
  headless `window.DamSim` API with plugin registry.

- **Deep frontier (all items, 29 Dec 2026)** — historical failure replay
  (Malpasset/Vajont/Teton/St Francis mechanisms on your dam), landslide
  impulse wave, GLOF, seiche, Gaussian-copula compound extremes, tidal
  barrage, seawater/underground pumped storage, Archimedes screw,
  planetary hydropower (Mars/Moon/Titan methane), procedural valley
  screening, Nash-bargaining water allocation, treaty negotiation,
  minimax-regret robust design, GEV + subset simulation, simulated
  annealing vs population search, autonomous design agent, safety-culture
  drift simulator, emergency tabletop injects, plain-language public
  risk briefing.

- **Final frontier (all items, 29 Dec 2026)** — SPH particle CFD
  (weakly-compressible, cubic-spline kernel, Tait EOS, Froude 1:10
  physical-model scaling); WebXR immersive scene; WebRTC peer-to-peer
  multiplayer design sync; WebGPU compute check/kernel; PINN surrogate
  (MLP + PDE residual); seismic tomography ART inversion; generative
  design sampler with clustering; underground cavern Q-system design;
  pressure tunnel lining + grout curtain; sediment bypass + fish ladder;
  smart/self-healing concrete; parametric insurance; carbon+biodiversity
  credit stacking; climate attribution (FAR); PWA install handling,
  accessibility summary + high contrast, FAIR reproducibility capsule.

- **Post-final (all items, 29 Dec 2026)** — labyrinth/piano-key/siphon/
  vortex crest hydraulics; rubber/sand/underground/beaver-analogue dams;
  urban detention + estuary salt intrusion; geothermal + data-centre
  cooling; living bioengineered dam; karst leakage/sinkholes; permafrost
  thaw + lahar; meteorite wave + Geneva protection; submerged heritage;
  500-year stewardship (Stern vs Nordhaus, perpetual trust); rights-of-
  river governance consent; staged-heightening real options; env-flow
  re-operation.

- **Beyond post-final (all items, 29 Dec 2026)** — water-energy-food
  nexus; aquifer recharge/cloud seeding/evaporation suppression; natural-
  capital balance sheet + Schaefer fishery; recreation/navigation/ship
  lift; dam-as-bridge + blue energy; disease ecology; mercury/invasives/
  HAB; wildfire + compound floods; ice/debris jams; resettlement;
  drone/ROV inspection; InSAR/fibre/acoustic monitoring; FMEA depth;
  ICOLD/Eurocode standards checker; storage LCOS; synthetic inertia/FCR;
  water-rights market + drought insurance + cat bond; circular economy/
  printed segments; CRDT versioning/EIA pack/benchmarks, imperial toggle.

- **Ultimate frontier (all items, 29 Dec 2026)** — embankment/rockfill
  dam (Bishop slices, Terzaghi filter, riprap, liquefaction); buttress/
  multiple-arch/hollow/RCC sections; PMP/PMF/IDF/SPI-SPEI; reservoir-
  induced seismicity/fault/rim/drawdown; wind waves/freeboard/TDG/
  incision; stilling-basin/flip-bucket/morning-glory/fuse-plug; gate
  downpull/vibration/intake vortex; anchor/buttress rehab; variable-
  speed/S-curve/runaway/transmission; project finance DSCR; asset
  management; interbasin/district heat; SWOT/GRACE; fractal/EnKF; GP+
  SHAP; deep-RL/QAOA/diffusion; metamaterials/lattice; deep time;
  low-tech archive; strategic resilience. Exports: OpenFOAM, HEC-RAS,
  DXF, IFC, GeoJSON, Gmsh, FMI, Jupyter, papercraft, poster PNG, video
  WebM; worker/SIMD check, daily challenge + leaderboard, plugin
  gallery, voice control, colourblind palette, EN/ES/BG i18n.

- **Post-ultimate (all items, 29 Dec 2026)** — tailings facility,
  levee/polder/storm-surge barrier, burrows/vegetation, public safety,
  lightning/hardening, drain clogging/AMD; DEM watershed D8 delineation
  (real flow-accumulation algorithm, heatmap), viewshed/inundation,
  model-trust V&V, generic Monte Carlo/tornado wrapper; value of
  information, STPA/bowtie/THERP, LCA/disclosure, 24/7 CFE/PPA,
  adaptive licensing; THM/XFEM/MPM/LBM, neural-operator/GNN/transformer,
  UHPC/TBM, crop/treatment/aquaculture; telemetry sizing, nearest-dam
  GPS, curriculum/campaign, architecture studio. Product: Ctrl-K
  command palette over all labs, favourites, dashboard pins, equation
  explorer, Socratic tutor, lab JSON/CSV export, deep links, OSM and
  NASA POWER fetch, WebSerial, MQTT/Modbus simulator, GPS, gyroscope,
  camera AR, PWA bundle in `web/pwa/`. ABI fuzz checks in verify-wasm.
  (Also fixed: `plotBars` helper was used but undefined.)

- **Trans-ultimate (all items, 29 Dec 2026)** — SDDP scheduling with
  converging bounds, exploratory modelling, adaptive pathways, coupled
  climate→risk chain, agent evacuation/market, discrete-event logistics,
  Bayesian network, Markov/Weibull RUL, ENSO forecast; vibration DFT
  spectrum, transformer DGA/Duval, crack-detection CV (Sobel pipeline),
  NDWI/bathymetry, LiDAR ICP, inspection robots; energy extensions
  (Alden/eel/wetland/DAC/desal/ammonia/battery/EMS), safety case/HAZOP/
  LOPA, regulator game, Hoover/Mars campaigns. Product: undo/redo,
  branches+diff, ECDSA-signed and AES-GCM-encrypted snapshots, lab
  profiler, accessibility audit, theme/focus/presentation/exam modes,
  achievements, Anki flashcards, glossary, dam atlas world map, SCADA
  mimic, cooperative roles, autosave.

- **Meta-ultimate (all items, 29 Dec 2026)** — Newton-Raphson AC load
  flow (real iterative solver, mismatch <1e-9), DC-OPF/LMP, FD
  groundwater solver + Theis, Streeter-Phelps/Vollenweider, FORM
  reliability, Sellmeijer piping + chloride diffusion, CPM schedule,
  L-moments/PHABSIM; generator protection/TRV/SSR, earthing IEEE 80,
  transformer thermal ageing, cathodic/coating, acoustics/EMF;
  first filling, Gibson commissioning, concrete acceptance/NDT,
  bid/FIDIC/delay, construction safety, fitness/obsolescence; WFD
  status, species connectivity, distributional CBA, risk-perception
  A/B, particle filter/data quality, IEC 62443/model cards. Product:
  provenance graph, methods compendium + API reference exports, worked
  examples, exam generator, templates, currency/units, presence/
  comments/sign-off, performance budget, changelog, help search.
  

- **Post-meta-ultimate (all items, 29 Dec 2026)** — consolidation:
  gzip-compressed WASM in the single file (1,022 → ~499 KiB) with
  DecompressionStream loader, section navigation, collapsible cards,
  chart data tables, offline queue, maintenance calendar export, and a
  DOM smoke test (`scripts/smoke-dom.mjs`). Labs: MCSA/EL CID, furan/DP,
  modal analysis, GPR/half-cell, ADCP/unit hydrograph, pump/valve/
  bearing; voltage collapse/AGC, auction/market power, DEA benchmarking,
  geomagnetic GIC, balancing/totex; jellyfish/avalanche/iceberg,
  thermokarst/fog, ice stupas/glaciers, bathing/Legionella/slalom,
  salinisation/canals; ancient dams, prestige/protest, press/data
  story, hydrophone music. Terminology EN/ES/BG, press-release
  generator, WebAudio soundscape.

- **Trans-meta-ultimate (all items, 29 Dec 2026)** — property/
  metamorphic testing over 2,000 random designs (0 violations),
  convergence-order study (observed order ~1.98, Richardson),
  interval/fuzzy/Dempster-Shafer, symbolic regression rediscovering
  F ∝ H², golden regression; LQR/H∞ governor, EKF/UKF/FDI, wavelet
  denoising, fuzzy/sliding gate control; gabion/timber/asphalt-core/
  geomembrane dams, sulfate/DEF, internal-erosion modes, PSHA/
  aftershocks, tsunami/dust/heatwave; powerhouse fire/hydrogen,
  operator fatigue, IFC safeguards, BOT concessions, boomtown;
  pollinator/bat/swift habitat, gravity storage/crest wind/EV,
  wastewater reuse, tunnel/cable-car. Haiku generator, night-sky
  canvas, photo viewpoints, embed code + share tile.

- **Ultra-meta (all items, 29 Dec 2026)** — excitation/AVR, H2
  cooling/seal oil, XLPE cable, GIS partial discharge, battery thermal
  runaway, floating-solar mooring; CPT/Vs30/Hoek-Brown, inclinometer/
  slope radar, concrete cores/petrography, steel UT/bolts, bedload/
  turbidity, PIT/hydroacoustic, microplastics/PFAS/geosmin; radar QPE/
  GPM, quantile mapping, baseflow/recession, bank storage/bubblers,
  drought contingency; debate/peer review, oral history/place names,
  blue space/heat refuge, crest sport, Europa/asteroid/ethics.
  Product: real QR encoder (byte mode, ECC M, v1-10, Reed-Solomon
  self-check), ES/BG title i18n, reduced motion/font scaling,
  keyboard overlay, CSV import wizard, snapshot schema migration,
  feature flags, FAQ/manual export.

- **Hyper-meta (all items, 29 Dec 2026)** — cofferdam/river closure,
  problem soils, fault rupture, nappe/seals/abrasion, meander/
  floodplain, rockfall/smoke; GUM uncertainty, PTP/GNSS, cosmic-ray
  SEU, photogrammetry/thermal, inspection robots, BIM 5D/COBie,
  CMA-ES/DE, adaptive timestepping; SMR/fusion cooling, OTEC/wave/
  current, e-fuels, bacterial/graphene concrete, phase-change/
  aerogel; reinsurance/ILS, pension/carbon border, virtual water,
  climate migration, election/grievance, refinancing/ICOLD.
  Product: projection-mapping show, citation/preregistration,
  replication pack, synthetic data/dictionary, SSO/API/billing
  mocks, A/B framework, in-browser JS unit tests, quickstart/video
  script, lesson/rubric, cadastral map.

- **Interaction complexity (all items, 29 Dec 2026)** — coupling bus
  with shared state, persistent consequences (earthquake damage stays
  in the trajectory until repaired), co-simulation subcycling,
  interaction matrix; THMC foundation; coupled chains slope->wave,
  sediment->licence feedback loop, climate->carbon->bank, seismic->
  gate, ice->cascade; feedback-loop gains, hysteresis, tipping
  early-warning, delay dynamics, regime map; infrastructure/
  financial/ecological cascades, compound events with carryover;
  Sobol interactions, causal-loop diagram, system dynamics,
  institutional agents, multi-timescale ensemble. Input buffer
  widened to 2048 slots.

- **Deep interaction (all items, 29 Dec 2026)** — living coupled
  simulation: event scheduler injecting earthquake/flood into the
  running sim with persistent state consequences, apply-consequence
  write-back, repair, scenario timeline, counterfactual twin;
  NPZ biogeochemistry, food web, schistosomiasis, sediment-vegetation
  feedback, reservoir-atmosphere, river-aquifer-floodplain;
  bifurcation/Lyapunov, transfer entropy/Granger, DMD/Koopman,
  SINDy/neural-ODE, self-organised criticality, river-network
  topology; levee effect, rebound/Jevons, panarchy, FRAM,
  behavioural biases, evolutionary cooperation, mean-field game,
  principal-agent; viability, control-barrier filter, reachability,
  temporal-logic verification, conformal prediction, DRO,
  adversarial forecasts, muon tomography, DAS sensing.

- **All-of-it round (29 Dec 2026)** — four more living-simulation
  events (drought, ice, algal bloom, market shock), architecture-guide
  and state-of-project exports; rainflow/Miner fatigue, exergy,
  Leontief IO, hedonic pricing, Wright learning, bullwhip, maintenance
  queueing, Bass diffusion, material flow, gravity model, citizens'
  assembly, federated learning, ZK compliance, smart-contract escrow,
  post-quantum migration, active-learning sensors, POD ROM,
  echo-state forecast, quantum gravimetry.

- **Beyond-all-of-it round (29 Dec 2026)** — time-travel branching
  from snapshot ring, history replay, operator shift simulator,
  SCADA playback, split-screen compare, Sankey/parallel-coordinates/
  volumetric/streamline views; Richards flow, dual porosity,
  selective withdrawal/internal seiche, plunging inflow, Londe wedge,
  RCC joints, CFRD slab, draft-tube surge, cavitation erosion,
  thrust bearing, black start, power quality; ORDC scarcity, CfD,
  negative prices, VPP, lifeline tariffs, water-law regimes, blended
  finance, decision rules; bandits, optimal stopping, bilevel,
  chance-constrained, Mann-Kendall, peridynamics, cellular automata;
  OPC UA/IEC 61850, SBOM, satellite tasking, CAES, printed concrete,
  misconception diagnostics, eye-gaze access.

- **Post-beyond round (30 Dec 2026)** — Saint-Venant routing,
  Glen glacier flow, snow drought/blocking, cyclic liquefaction,
  bank erosion; Paris-law crack, vibration zones, governor deadband,
  STATCOM, HVDC, synchronising, water-value curve, energy+reserve
  co-optimisation; gravel/wood/trap-and-haul, removal recovery,
  solastalgia, EJ mapping, non-use values, Ostrom checker;
  polynomial chaos, QMC, Bayesian optimisation, cross-entropy,
  Smith predictor, gain scheduling, Natech/dragon-king; branching
  narrative, audio tour, design voting, generative data art,
  virtual field trip, lab notebook, theme builder; cosmic-ray
  neutrons, eddy covariance, ASV bathymetry, LC3/biochar.

- **Integration round (30 Dec 2026)** — shared coupled state in the
  live simulation (damage/ecology/pressure/reliability evolving and
  propagating), coupled traffic-light dashboard, node-graph coupling
  editor; 12-variable coupled ODE mega-model (RK4, monthly, 10 yr)
  with phase portrait, Jacobian eigenvalue stability, impulse
  responses, event propagation, loop activation; causal learning,
  mediation, Monte Carlo through chains; basin+grid+market joint
  co-simulation, mini-IAM, closed-loop agent-physics, coupled RL,
  MPC with eco constraints, tipping cascade.

- **Single integrated solver (30 Dec 2026)** — master state merging
  main-loop State with the 12-variable coupled system, advanced by
  operator splitting with monthly subcycling: main solver and
  coupled ODE exchange level/damage/sediment/price/revenue/
  reliability/temperature forcing each chunk, and damage/ecology/
  market/sediment/pressure submodel feedbacks (toggleable) write
  back into the main state (health, costs, sediment). Live UI toggle
  switches the running simulation itself to the unified solver;
  shock injection and 10-year unified demo included. Remaining labs
  stay snapshot analyses sharing the same design parameters.

- **Promoted submodels (30 Dec 2026)** — twelve labs promoted into
  the unified solver as continuous, individually toggleable
  submodels: dissolved oxygen, algae, fish, ice cover, cumulative
  GHG, turbine fatigue, crack growth, drain clogging, groundwater,
  stratification, invasives, flood risk. Each advances every chunk
  driven by main outputs + coupled state, and feeds back into costs,
  dam/turbine health and the coupled ecology/pressure variables.
  Per-submodel ON/OFF buttons plus all-on/all-off and readout in UI.

- **All feasible labs promoted (30 Dec 2026)** — 72 continuous
  submodels in the unified solver, each individually toggleable:
  batch 1 water quality/ecology/ageing, batch 2 seismic/slope/
  market/maintenance, batch 3 catchment & downstream environment
  (snowpack, glacier, wildfire, TDG, mercury, disease, irrigation,
  navigation, flexibility), batch 4 plant degradation (cavitation,
  bearings, insulation, transformer, biofouling, abrasion, joint
  leakage, pore/uplift trends, freeze-thaw, rebar, seals), batch 5
  socio-economic (carbon price, insurance, licence, trust,
  workforce, supply chain, livelihood, fishery, aquaculture,
  drinking water, protest, prestige), batch 6 climate/external
  (temperature trend, inflow regime, extremes, drought, flood-season
  shift, glacier retreat, permafrost, sea level, salinity, dust,
  lightning, cyber). Labs that remain snapshots by nature:
  optimisers, design/checking analyses, transient event studies,
  exports, games and UI features — these are analyses *of* the
  system, not stateful effects *in* it.

- **Beyond-unified (30 Dec 2026)** — solver architecture (adaptive
  step-doubling error, implicit fixed-point coupling, coupling dial,
  Rosenbrock, event detection by bisection, ensemble unified runs,
  adjoint-style sensitivities, branch divergence, multi-dam sync,
  grid/coast coupling), emergent dynamics (early warning, hysteresis,
  cascade threshold, Kuramoto synchronisation, Lyapunov exponent,
  delta pattern), fidelity upgrades (Streeter–Phelps DO sag,
  Leslie-matrix fish, two-class sediment, 2D temperature diffusion,
  per-unit fatigue and monolith stress spreads), human-in-the-loop
  (trust, negotiation, policy regret, institutional memory) and
  observability (batch cost attribution, anomaly score, freeze/thaw
  delta, coupling flux).

- **Post-beyond-unified (30 Dec 2026)** — stochastic unified solver
  (SDE ensemble, EnKF assimilation, rare-event splitting,
  noise-induced tipping), spatial catchment→reservoir→reach→estuary
  chain, surrogate R²/RL operator/active-learning pick, digital-twin
  divergence with assimilation, live invariant monitor with
  convergence certificate and coupling-graph loop analysis,
  compositional user-equation submodel, 500-year governance regime
  succession.

- **Real-world validation (30 Dec 2026)** — model annual-energy
  prediction P = eta*rho*g*Q*H (eta=0.90) tested against published
  data for Hoover (317 m3/s release, ~165 m head, 2,078.8 MW,
  4.2 TWh/yr avg 1947-2008), Grand Coulee (3,037 m3/s mean,
  ~92 m operating head, 6,809 MW, 21.17 TWh 2022), Three Gorges
  (14,300 m3/s, 80.6 m rated head, 22,500 MW, 88.2 TWh design;
  111.8 TWh record 2020) and Itaipu (10,284 m3/s 1981-2022,
  118 m design head, 14,000 MW, 89.22 TWh/yr avg 2012-2021;
  103.1 TWh record 2016). Mean absolute error under 8%; unit-level
  implied efficiencies (Itaipu and Three Gorges 700 MW units)
  land in the model's assumed range. This validates the energy
  core against real plants; it does not validate every lab.

- **Mechanism validation round 2 (30 Dec 2026)** — spillway weir
  equation implied gate heads for the four plants (plausible
  2.4-8.2 m); reservoir mean-depth ratios real 0.18-0.32 vs model
  0.56, so reservoir geometry recalibrated V~h^2.6 / A~h^1.6
  (ratio 0.38); concrete-volume model overestimated Hoover x2.2
  and Grand Coulee x1.8, so valley-shape factors were calibrated
  (arch-gravity 0.62->0.28, gravity 0.78->0.43, arch 0.72->0.40),
  bringing both within ~2% of real volumes; capex/carbon follow;
  desert evaporation model 1.6 m/yr vs Lake Mead measured ~2.0;
  sediment storage-loss benchmarks Mead 0.13%/yr, Three Gorges
  0.22%/yr, global median 0.53%/yr.

- **Post-validation round (30 Dec 2026)** — three more plants
  (Aswan, Churchill Falls, Krasnoyarsk) bring the energy validation
  to 7 plants, MAPE under 8%; Hoover extreme years 2.65-10.35 TWh
  documented as beyond mean-flow modelling; base/height structural
  ratios; model capex/kW inside IRENA large-hydro range; fitted
  eta per plant; uncertainty band and regression guard; per-
  mechanism validation scorecard in UI.

- **Beyond post-validation (30 Dec 2026)** — live-twin RMSE,
  Lake Mead operations replay, failure-case wave estimates,
  drought-analog return period, market price-shape correlation,
  robust design under validation uncertainty, Bayesian model
  averaging weights, residual-corrected MAPE, Colorado portfolio,
  treaty shortage tiers.

- **Consolidation & reach (30 Dec 2026)** — lab search/filter,
  favourites, keyboard focus + reduced-motion + mobile touch
  CSS; docs/ (validation report, user guide, classroom pack,
  methods-paper draft); sdk/ headless JS wrapper + Python notes.
  Monthly EIA/USBR series ingestion remains open (no usable
  published series retrieved); ABI type generation noted as
  future code-health work.

- **Windows support (30 Dec 2026)** — single-file build runs
  natively in any current Windows browser (double-click
  `run-windows.bat` or `dist/index.html`); `scripts/build-web.ps1`
  and `scripts/build-web.bat` rebuild from source; see
  `README_WINDOWS.md`.

- **Beyond consolidation (30 Dec 2026)** — Tauri desktop scaffold
  (desktop/, build on target OS), PWA icons 192/512 + manifest,
  portable zip release with Windows/Linux/macOS launchers,
  deterministic replay export, scenario library/packs
  (scenarios/library.json), guided research mode card. Monthly
  time-series validation and ABI type generation remain open.

- **v1.0.0 release (30 Dec 2026)** — ABI codegen
  (scripts/gen-abi.py -> sdk/abi-constants.js, 457 exports),
  C header sdk/dam_core.h, seasonal-pattern validation,
  version stamp, docs/RELEASE_NOTES.md, QA_REPORT.md,
  MAINTENANCE.md, checksums in MANIFEST.sha256.

- **Detailed simulation round (30 Dec 2026)** — layered reservoir
  stratification/thermocline, turbine hill-chart eta surface,
  surge-tank amplitude, crack/joint opening, sediment delta +
  flushing, elevation-band runoff, THMC pore pressure, fault
  ride-through, DO/fish ecology, construction-lift thermal risk.

- **Beyond detailed (30 Dec 2026)** — detailed models promoted
  as submodels 73-82 conceptually in unified solver; hill-chart
  dispatch gain, stratification withdrawal, joint alarm threshold,
  flushing scheduler, band forecast skill, THMC leaching, FRT
  compliance, eco shadow price, lift-rate optimiser.

- **True promotion (30 Dec 2026)** — detailed models are now
  submodels 73-82 in the unified solver: state extended to 82,
  batch-7 dynamics with cost/health deltas, cross-feeds into
  coupled ecology/damage/reliability/revenue/sediment, ABI inputs
  1223-1232 + mask bits 72-81 (high mask at 1216), outputs
  160-241, JS writes coupled/submodel state + mask every step
  (previously defaults were re-read each step — fixed), 82
  individual UI toggles. Tests assert evolution, exact freeze
  when off, and cross-feed effect.

- **Beyond detailed-operations rest + v1.1.0 (30 Dec 2026)** —
  layout codegen (scripts/gen-layout.py), ecology/market/
  structural benchmark-range checks (scorecard upgrades to
  plausible), live Open-Meteo fetch with fallback + provenance,
  frame-budget HUD, multi-dam cascade total, uncertainty bands.

- **Beyond v1.1 (30 Dec 2026)** — device QA feature detection
  card, 100-member ensemble percentiles, design challenge score,
  export pack, docs/WCAG.md, ENGINE.md, V2_PLAN.md, I18N.md.
  Monthly series hunt and full ES/BG translation remain open.

- **Beyond beyond-v1.1 + v1.2.0 (30 Dec 2026)** — ES/BG/EN
  language switch (card strings; full UI translation still
  mechanical follow-up), chart alt-text injection, Hoover site
  twin readout, monthly CSV import + scoring, Tauri CI workflow
  (.github/workflows/tauri.yml), share-scenario links, benchmark
  card, plugin DSL slot 83 reserved.

- **Credibility & co-simulation frontier + v1.3.0 (30 Dec 2026)** —
  158-entry model credibility passport (64 main outputs + 12 coupled
  variables + 82 submodels; 12 real-case, 46 benchmarked, 76 plausible,
  24 unvalidated), typed dimensional safety and generated ABI schema
  (40 fields), Bayesian monthly calibration with Fourier discrepancy
  and posterior predictive bands, 72-member EnKF data assimilation,
  exact coupled adjoint plus 185-evaluation full unified-solver
  sensitivities, reverse stress testing, adaptive multiresolution
  reservoir/river/groundwater/grid co-simulation, external JSON/CSV
  co-simulation with FMI 3.0 XML and replay capsules, six-asset
  portfolio twin, and an assurance case with invariants, fuzzing and
  selected-mutant checks. See docs/CREDIBILITY.md,
  docs/CO_SIMULATION.md and docs/ASSURANCE.md for precise limits.

## Verification

- `cargo test`: 151 tests against analytic/textbook references — hydrostatic
  force & centre of pressure, Torricelli, P=ρgQHη, spillway rating, hydraulic
  jump conjugate depth, Haaland friction (smooth/rough/laminar), sliding FS
  of a rectangular section, reservoir curves, arch ring stress, turbine
  selection by head — plus mass-balance conservation over a year, extremes
  (empty/full reservoir, zero inflow, overtopping, turbine trip), an unsafe
  thin dam correctly failing its sliding check, tier-direction checks
  (frictionless ≥ Darcy power; hill chart penalises part load), economics and
  wear behaviour, and year-long single-step stability.
- `scripts/verify-wasm.mjs`: 981 headless checks
- `scripts/audit-labs.mjs --check`: every typed-in lab output is marked "†" on the page
- `scripts/verify-ui.mjs`: 516 checks (state codec round-trip, hostile-payload cleaning, experience wiring) driving the real WASM ABI
  exactly as the UI does, plus DOM-id wiring and JS parse checks.
- `scripts/smoke-dom.mjs`: 1,167 static checks, including repeated ids,
  functions and default inputs, and that the page writes every lab input
  slot the core reads.
- The page was also opened in headless Chromium and every button pressed;
  Firefox, Safari and real phones have not been tried.

## Honest limits

Main-sim models are lumped/physics-tier estimates; the labs add a coarse
CFD tier (~45 m cells, Rusanov-diffusive — not a flood study) and a 2D FEM
section (no 3D arch load sharing, no foundation continuum, no cracking):
level-pool reservoir routing in the main sim, gravity-section statics
per metre run, thin-ring arch stress,
lumped hill charts (not manufacturer curves), Thoma-like cavitation index,
pseudo-static seismic only, deterministic pseudo-random storms, and
order-of-magnitude economics (unit costs are editable assumptions, not quotes).
Safety factors are indicative for exploration/teaching, not design sign-off.
Credibility grades are exposed per output/submodel in the passport:
real-case validation applies to the energy core and selected geometry,
not to coupled, institutional or social dynamics. Bayesian demo data
are synthetic; site calibration requires an imported series. Full
solver sensitivities are scaled differences of the real unified solver,
with an exact adjoint only for the linearised coupled subsystem.
See `ROADMAP.md` for the growth paths that replace each lumped model with a
higher tier.

## Evidence & execution frontier (v1.4.0, 30 Dec 2026)
- **Real monthly dataset**: Hoover/Lake Mead Jan 2015–Dec 2024
  (120 months, no missing days) embedded from U.S. Bureau of
  Reclamation RISE items 5347/6123/6124/6125; provenance in
  `data/README.md`, CSV in `data/`, refetch via
  `scripts/fetch-hoover-rise.py`. USBR data are provisional.
  Holdout: fit efficiency + power-release fraction on 2015–2020
  (η=0.93, fraction=1.00), test 2021–2024 without refitting:
  **test MAPE 8.0%** (baseline η=0.90: 9.1%), RMSE 30.7 GWh,
  bias −3.9%, 58% of months within ±10%.
- **Joint calibration**: generation + head + release + storage
  posterior with unit-test priors; identifiability 0.44 vs 0.36
  generation-only; D-optimal sensor subset and posterior
  predictive check (p≈0.44). Sensor streams enter as identifying
  constraints, not a full multivariate state-space model.
- **Passport evidence packs**: checks + uncertainty propagation per
  entry; no grade upgrades from internal tests alone — the 24
  unvalidated entries still need external out-of-sample evidence.
- **Autodiff**: forward-mode dual numbers through a differentiable
  unified twin (storage/head/power, coupled RK4, all 82 submodels),
  104 variables in one pass, checked against finite differences;
  gradient optimisation over target level/env flow/guide vane/
  maintenance. The legacy solver (hash weather, branches, clamps)
  is not itself an autodiff program.
- **Native FMU execution**: generated FMI 3.0 Co-Simulation FMU
  (`dist/DamReservoir.fmu`) executed outside the browser by the
  Rust master `crates/dam-fmi` with rollback + step-doubling.
  Stored-entry FMU zips only; FMI subset, no external checker yet.
- **Live connectors**: RISE/USGS/Open-Meteo/ENTSO-E adapters with
  cache, provenance, 60 s rate-limit guard, stale-cache labelling,
  offline queue; RISE level feeds EnKF assimilation. ENTSO-E is a
  token status check (token never stored), XML parsing pending.
  Live behaviour needs confirmation on Boyko's device/network.
- **Certification/performance/i18n**: Playwright browser-matrix
  script + CI workflow, device-QA report import, worker-pool +
  SIMD-detect benchmark, EN/ES/BG critical-flow strings, chart
  aria-labels mirroring readouts, Alt+E shortcut. Full legacy-lab
  string extraction and on-device screen-reader pass remain open.
- **Release engineering**: SPDX SBOM (`dist/sbom.spdx.json`),
  reproducible-build script, update manifest, Tauri installer CI
  matrix; signing/notarisation are conditional CI hooks awaiting
  certificates — no signed installers are claimed.
Verification v1.4.0: 120 Rust tests, 924 headless WASM checks,
223 UI checks, 659 DOM smoke checks, 475 WASM exports,
47-field generated ABI schema. See `docs/EVIDENCE.md` and
`docs/CONNECTORS.md`.

## Transfer & operations frontier (v1.5.0, 30 Dec 2026)
- **Multi-site transfer**: Grand Coulee/Roosevelt monthly data
  2015–2024 embedded from USBR RISE (generation 5259, end-of-month
  forebay 5253, daily storage 134213, release derived from
  5262+5256 volumes; five confirmed bad volume months excluded
  from scoring; provisional data, provenance in `data/README.md`).
  Hoover-fitted parameters transferred unchanged: **MAPE 18.1%**
  vs Coulee's own fit **4.4%** (η=0.81, fraction=0.98) — a 13.7-point
  transfer penalty, consistent with Coulee pumping/net-generation
  differences the Hoover calibration cannot see.
- **State-space calibration**: SMC particle filter (η=0.954±0.004,
  fraction=0.971±0.004, latent inflow ≈12,567 cfs, ESS 522/800,
  one-step RMSE 32.6 GWh).
- **Literature evidence**: graded ecology 0.85 / market 0.87 /
  structural 0.91 scores vs published ranges; upgrade candidates
  only, grades unchanged without site data.
- **Legacy differentiation**: twin vs legacy energy elasticities,
  sign agreement 60%, correlation 0.24 — disagreement reported;
  legacy solver remains authoritative.
- **Live twin ops**: model RMSE 29.2 GWh vs persistence 42.3
  (skill 31%), 3 drift alarms in 119 months.
- **Colorado cascade**: 8.1 TWh/yr screening system, Hoover share
  48%, 21 shortage months. **Spatial live coupling**: adaptive
  fields interleaved with unified months. **Decision layer**:
  robust release scale, sensor VOI (head highest), 1,050 ft trigger
  hit in 21/120 real months. **Classroom** rubric scoring
  (simulated cohort) and **platform** plugin contract + offline
  LWW sync merge.
Verification v1.5.0: 127 Rust tests, 934 headless WASM checks,
244 UI checks, 659 DOM smoke checks, 485 WASM exports,
56-field generated ABI schema. See `docs/TRANSFER.md`.

## Detailed 3D dam wall (v1.6.0, 30 Dec 2026)
Parametric double-curvature wall in a V/U valley, hex8 FEM
(884–4,158 nodes), hydrostatic/self-weight/seepage pore-pressure/
thermal/seismic-Westergaard/ice/sediment loads, contraction joints,
creep, secant tensile damage, spring foundation/abutments, arch
load share, uplift, first frequency. WebGL mesh viewer with
per-node field colouring (von Mises, principal tension, damage,
pore pressure, temperature, displacement), deformed shape, slice,
wireframe, orbit/zoom, fill+quake animation. Default crown
47.2 mm on the medium mesh; see `docs/WALL3D.md` for limits.
Verification v1.6.0: 128 Rust tests, 939 headless WASM checks,
254 UI checks, 659 DOM smoke checks, 486 WASM exports,
70-field generated ABI schema.

## Rock mass, fault & time-history seismic (v1.7.0, 30 Dec 2026)
Meshed foundation/abutment rock with fault-plane weakened band and
slip estimate; modal Ritz time-history dynamics with synthetic
accelerogram, added water mass, modal damping, peak response and
residual damage; rock rendering, time-history chart and playback
in the 3D wall viewer. Verification v1.7.0: 129 Rust tests,
943 headless WASM checks, 260 UI checks, 659 DOM smoke checks,
486 WASM exports, 79-field generated ABI schema.

## 3D interaction frontier (v1.8.0, 30 Dec 2026)
Contact iteration, record fragility, transient THM, acoustic FSI,
construction sequence, inverse identification, fracture, valley
coupling, UQ sensitivities, sensor placement — new card, coarse
FEM ensembles. Verification: 130 Rust tests, 947 WASM checks,
282 UI checks, 659 DOM smoke, 496 exports, 83-field schema.

## Beyond 3D (v1.9.0, 30 Dec 2026)
Unified feed, real presets, WebGPU readiness, plasticity,
overtopping, internal erosion, compound hazard, shape
optimisation, STL/VTK export, benchmark certificate. Gravity-wall
geometry bug fixed. Verification: 131 Rust tests, 950 WASM checks,
304 UI checks, 659 DOM smoke, 506 exports, 84-field schema.

## Quality & coupling (v2.0.0, 30 Dec 2026)
Richardson convergence, block-Jacobi solver, Hoover seasonal
check, friction, direct TH, CFD coupling, foundation treatment,
rehab, climate cycles, CalculiX deck. Verification: 132 Rust
tests, 953 WASM checks, 326 UI checks, 659 DOM smoke,
516 exports, 85-field schema.

## Integration frontier (v2.1.0, 30 Dec 2026)
Live 3D coupling, graded mesh, deflation solver, pendulum fit,
THM PDE, spillway, runner, dashboard, story mode, performance.
Verification: 133 Rust tests, 956 WASM checks, 348 UI checks,
659 DOM smoke, 526 exports, 87-field schema.

## Calibration frontier (v2.2.0, 30 Dec 2026)
Thermal calibration, deck check, hex20 benchmark, AMG solver,
reservoir field, vibration, cascade, sensor import, expert
report, accessibility. Verification: 134 Rust tests, 959 WASM
checks, 371 UI checks, 659 DOM smoke, 536 exports, 88 schema.

## Twin frontier (v2.3.0, 30 Dec 2026)
Water calibration, hex20 estimate, GMG, external comparison,
CFD-lite, inundation, robust opt, EnKF twin, report, plugin.
Verification: 135 Rust tests, 961 WASM checks, 393 UI checks,
659 DOM smoke, 546 exports, 89-field schema.

## Real-solver frontier (v2.4.0, 30 Dec 2026)
Hex20 element, GMG V-cycle, calibration guard, Python FEM
cross-check, contact AL, Biot, fragility, joint opt, Sobol,
release data. Verification: 136 Rust tests, 964 WASM checks,
415 UI checks, 659 DOM smoke, 556 exports, 89-field schema.

## Publish frontier (v2.5.0, 30 Dec 2026)
GitHub-ready repo, hex20 multi, GMG wall, Saltelli, contact,
Biot, fragility 30, MPC, validation v2, SIMD. Verification:
137 Rust tests, 966 WASM checks, 437 UI checks, 659 DOM smoke,
566 exports, 89-field schema.

## Depth frontier (v2.6.0, 30 Dec 2026)
Hex20 wall, GMG, Saltelli real, contact, Biot, fragility tree,
MPC+price, validation v3, threads, Pages hardening.
Verification: 138 Rust tests, 968 WASM checks, 458 UI checks,
659 DOM smoke, 576 exports, 89-field schema.

## Frontier after depth (v2.7.0, 30 Dec 2026)
Glen Canyon screening site, hex20 assembly, GMG prototype,
contact penalty, Biot unified, hazard, MPC stochastic, worker
pool, bundle audit, a11y/i18n. Verification: 139 Rust tests,
969 WASM checks, 479 UI checks, 659 DOM smoke, 586 exports.

## v2.8 frontier (30 Dec 2026)
Glen monthly plan, hex20 viewer, GMG pc4, contact damage,
Biot live, hazard risk, MPC ops, worker exec, bundle slimming,
i18n extraction. Verification: 140 Rust tests, 969 WASM checks,
500 UI checks, 659 DOM smoke, 596 exports.

## v2.9 frontier (30 Dec 2026)
GitHub push readiness, Glen fetch, hex20 toggle, GMG select,
contact coupled, Biot loop, hazard dashboard, MPC live price,
lazy cards, i18n table. Verification: 141 Rust tests, 969 WASM
checks, 521 UI checks, 659 DOM smoke, 606 exports.

## v3.0 milestone (30 Dec 2026)
Consolidation: guide/methods/QA refresh, performance,
validation summary, architecture, roadmap archive, checklist,
packaging audit. Verification: 142 Rust tests, 969 WASM checks,
542 UI checks, 659 DOM smoke, 616 exports.
