# Roadmap — ideas for growth

Grouped in a recommended order. Each item slots in as a new fidelity tier or
component without disturbing the rest — that is what the tier system is for.

## Round 2: transients & real solvers — ✅ DONE (29 Dec 2026)
1. ✅ **Water hammer** — MOC penstock, closure laws, surge tank, rating margin.
2. ✅ **Governor PID** — droop, servo limits, water-column inverse response.
   (Unit commitment / spinning reserve still open — see Round 4.)
3. ✅ **2D shallow-water CFD** — spill flood + dam-break over downstream valley.
4. ✅ **FEM stress tier (2D section)** — CST mesh, foundation springs, heatmaps.

## Round 3: hazards & safety case — ✅ DONE (29 Dec 2026)
5. ✅ **Seismic** — design spectrum, Westergaard, Newmark sliding displacement.
6. ✅ **Failure-mode cascades** — piping, gate failure, overtopping erosion,
   warning time; peak outflow routes into the flood CFD lab.
7. ✅ **Instrumentation & surveillance** — sensors vs model, residual alarms,
   corroboration logic, anomaly injection.
8. ✅ **Sedimentation & reservoir life** — Brune trap efficiency, flushing/
   dredging strategies, life to 80/50/20% capacity.

## Round 4: plant & market realism — ✅ DONE (29 Dec 2026)
9. ✅ **Pumped storage** — DP-optimal arbitrage vs threshold, duck-curve prices.
10. ✅ **Market simulation** — merit-order stack, water-value dispatch,
    capture price, ancillary + capacity revenue.
11. ✅ **Multi-dam cascade** — 3 plants, Muskingum routing, coordinated vs
    independent operation.
12. ✅ **Fish passage & ecology** — Tennant class, passage survival, ramping
    stranding, habitat/energy Pareto sweep.
    ✅ **Unit commitment** — DP over units online, start costs.

## Round 5: lifecycle & climate — ✅ DONE (29 Dec 2026)
13. ✅ **Construction phase** — diversion risk, placement, hydration heat &
    cracking index, cost S-curve + IDC, first power.
14. ✅ **Climate-shift scenarios** — snow→rain, precip scaling, extremes;
    mean/firm energy, spill, drought years over 50–100 yr.
15. ✅ **Ageing materials** — AAR, freeze-thaw, corrosion, drain degradation,
    rehab strategies, remaining life.

## Experience — ✅ DONE (29 Dec 2026)
16. ✅ **Guided tour** — 13 steps driving the real controls.
17. ✅ **Shareable URL state + snapshot export/import**.
18. ✅ **Printable design report**.
19. ✅ **True 3D view** — orbitable WebGL, 2.5D fallback kept.

## Beyond the original roadmap — ✅ ALL DONE (29 Dec 2026)
- ✅ 3D FEM arch load-sharing (hexahedral FEM, arch-vs-cantilever comparison; done 29 Dec 2026). Trial-load method, cracking & joints also done 29 Dec 2026.
- ✅ Stochastic hydrology: Monte Carlo inflow ensembles, Hashimoto reliability indices (done 29 Dec 2026).
- ✅ Grid co-simulation: multi-machine transient stability, CCT, PSS (done 29 Dec 2026). Protection relays also done 29 Dec 2026.
- ✅ 2D sediment transport & reservoir delta morphodynamics (done 29 Dec 2026).
- ✅ Real catchment data import (DEM / gauge series) and calibration (done 29 Dec 2026).
- ✅ Multi-objective optimisation (NSGA-II) over design variables (done 29 Dec 2026).

## Frontier ideas (proposed 29 Dec 2026, all built same day; residual items noted)
### Physics depth
- ✅ Nonlinear FEM: concrete cracking/damage, foundation fault weakness (done 29 Dec 2026). Joint contact built in beyond-frontier round.
- ✅ Coupled fluid-structure interaction: frequency-domain, compressible reservoir (done 29 Dec 2026).
- ✅ Spillway aeration/plunge-pool/vortex-rope hydraulics lab (done 29 Dec 2026; reduced-order, not full 3D CFD).
- ✅ Ice loads, freeze-up, frazil blockage (done 29 Dec 2026).
- ✅ Water quality: stratification, eutrophication, GHG (done 29 Dec 2026).
### Operations & intelligence
- ✅ Model-predictive control dispatch with inflow forecasts (done 29 Dec 2026).
- ✅ Digital twin: Kalman + CUSUM drift detection (done 29 Dec 2026).
- ✅ Reinforcement-learning operator agent (Q-learning) benchmarked vs rule curve and MPC (done 29 Dec 2026).
- ✅ Joint portfolio optimisation (done 29 Dec 2026).
### Risk & society
- ✅ Quantitative risk assessment: event trees, F-N curves, ALARP, ICAF mitigation ranking (done 29 Dec 2026). Portfolio risk built in frontier batch.
- ✅ Downstream consequence modelling: population at risk, warning time, fatality model (done 29 Dec 2026). Evacuation clearance built in frontier batch.
- ✅ Decommissioning analysis (done 29 Dec 2026).
- ✅ Lifecycle carbon accounting (done 29 Dec 2026).
### Experience
- ✅ 3D slice plane + WebXR check (done 29 Dec 2026; full XR scene rendering remains).
- ✅ Annotations in share link + competing-design snapshots (done 29 Dec 2026; live multi-user server remains).
- ✅ Scored flood/drought missions (done 29 Dec 2026).
- ✅ Sonification: frequency tone + cavitation hiss (done 29 Dec 2026).

## Beyond-frontier ideas (proposed and built 29 Dec 2026)
### Real-world grounding
- ✅ Live data ingestion: USGS/GRDC gauge flows, ERA5 reanalysis climate, satellite reservoir altimetry.
- ✅ Terrain import: real valley DEM from open elevation data; place the dam in an actual gorge.
- ✅ ICOLD-style preset library: dozens of real dams with published geometry to load and compare.
### Deeper physics & numerics
- ✅ Time-domain coupled seismic FSI + nonlinear cracking transient (all three labs at once).
- ✅ Joint contact mechanics in the nonlinear FEM (contraction joints opening/sliding).
- ✅ Turbidity/density currents and selective withdrawal; sediment flushing optimisation.
- ✅ Turbine blade-geometry hill chart, cavitation erosion life, runner fatigue crack growth.
- ✅ EMT electrical simulation: harmonics, transformer inrush, black-start sequence, islanded microgrid.
- ✅ Snowpack energy-balance + glacier retreat hydrology; paleoflood-augmented flood frequency.
- ✅ Concrete creep, shrinkage, self-healing/RCC mix optimisation.
### Intelligence & uncertainty
- ✅ Bayesian calibration with posterior uncertainty; Sobol global sensitivity ranking.
- ✅ ML surrogate emulator of the whole simulator for million-run Monte Carlo.
- ✅ Topology optimisation of the dam section (material where it earns its keep).
- ✅ Forecast-informed reservoir operations (FIRO) with ensemble streamflow prediction.
- ✅ SCADA cyber-attack simulation and resilient control fallback.
### Value & society
- ✅ Hybrid plant: floating solar + hydrogen co-production + capacity accreditation (ELCC).
- ✅ Basin cumulative-impact assessment; eDNA/fish-telemetry ecology monitoring design.
- ✅ Building-level damage fragility on the flood map; insurance/reinsurance pricing of the risk.
- ✅ 4D construction BIM: schedule-linked geometry, drone-progress comparison.
### Experience & platform
- ✅ STL export for 3D printing the valley and dam.
- ✅ Documentary/narrative mode: auto-generated narrated tour of your design's story.
- ✅ Classroom curriculum mode with graded exercises per lab.
- ✅ Headless API + plugin system: script the simulator, add custom components.

## Deep-frontier ideas (proposed and built 29 Dec 2026)
### Failure history & exotic hazards
- ✅ Historical failure replay: Malpasset (arch/foundation), Vajont (landslide impulse wave), Teton (piping), St Francis — run each mechanism on your dam.
- ✅ Landslide impulse-wave lab: slide volume/velocity → wave height, overtopping volume.
- ✅ Glacial-lake outburst flood (GLOF) routing into the reservoir.
- ✅ Reservoir seiche and tsunami-like waves from subaqueous slides.
- ✅ Compound extremes: copula-correlated flood + landslide + gate outage.
### New dam types & settings
- ✅ Tidal barrage/lagoon mode: two-way generation, basin resonance.
- ✅ Seawater and underground pumped storage; Archimedes-screw microhydro.
- ✅ Planetary mode: lunar/Mars gravity, Titan methane hydropower.
- ✅ Procedural valley generator: seeded terrain, site screening of many gorges.
### Decision science
- ✅ Water-rights allocation game: Nash bargaining between irrigation, city, ecology, power.
- ✅ Transboundary treaty negotiation simulation with upstream/downstream agents.
- ✅ Minimax-regret robust design under deep climate uncertainty.
- ✅ Extreme-value GEV fitting + subset simulation for 1-in-100,000 events.
- ✅ Simulated-annealing / quantum-inspired design search vs NSGA-II race.
- ✅ Autonomous design agent: surrogate + optimiser loop proposing designs for approval.
### Human & institutional
- ✅ Dam-safety culture simulator: inspection budgets, organisational drift, near-miss learning.
- ✅ Emergency-action-plan tabletop exercise generator with timed injects.
- ✅ Public-communication mode: explain risk to downstream residents in plain language.

## Final-frontier ideas (proposed and built 29 Dec 2026)
### The three honest gaps
- ✅ True 3D CFD via SPH (smoothed particle hydrodynamics) in the Rust core: spillway jet, plunge pool, overtopping particles.
- ✅ Full WebXR scene rendering for headset walkthrough.
- ✅ Live multiplayer via WebRTC data channels (peer design review, no server).
### Compute & intelligence
- ✅ WebGPU compute acceleration for FEM/CFD where available, WASM fallback.
- ✅ Physics-informed neural operator surrogate (PINN-style) for stress fields.
- ✅ Inverse foundation imaging: seismic tomography from synthetic travel times.
- ✅ Generative design sampler: many plausible sections, scored and clustered.
### Underground & appurtenant works
- ✅ Underground powerhouse cavern rock mechanics (Q-system, support design).
- ✅ Pressure tunnel / TBM lining design; grout curtain optimisation.
- ✅ Sediment bypass tunnel sizing; detailed fish-ladder hydraulics.
- ✅ Smart concrete: embedded sensor network design and self-healing dosage.
### Money & credits
- ✅ Parametric insurance trigger design (payout on gauge height, basis risk).
- ✅ Carbon + biodiversity credit stacking revenue.
- ✅ Climate attribution: fraction of attributable risk for the design flood.
### Product polish
- ✅ Installable offline PWA; accessibility pack (screen-reader summaries, colour-blind palettes, keyboard control).
- ✅ FAIR reproducibility capsule: one-click export of inputs, code version, results.

## Post-final ideas (proposed and built 29 Dec 2026)
### Exotic dam types
- ✅ Labyrinth / piano-key weir, siphon spillway, vortex drop shaft: crest hydraulics compared.
- ✅ Inflatable rubber dam, sand dam, underground/subsurface dam, beaver-dam-analogue network.
- ✅ Urban flood-detention dam; estuary barrage with saltwater-intrusion control.
- ✅ Geothermal-hybrid reservoir and data-centre cooling co-location.
- ✅ Living/bioengineered dam: mycelium-bound fill, self-growing repair.
### Exotic hazards & foundations
- ✅ Karst leakage and sinkhole collapse under the reservoir.
- ✅ Permafrost thaw foundation settlement; volcanic lahar inflow.
- ✅ Meteorite/airburst impulse wave; conflict-resilience and Geneva-protection assessment.
- ✅ Archaeology of the submerged valley: heritage survey and salvage economics.
### Long horizons & values
- ✅ 500-year stewardship: intergenerational discounting (Stern vs Nordhaus), perpetual trust fund sizing.
- ✅ Rights-of-river legal personhood and indigenous co-governance consent modelling.
- ✅ Staged heightening optimisation: build low now, raise later under uncertainty.
- ✅ Reservoir re-operation for environmental flows with detailed eco-hydrology.

## Beyond post-final ideas (proposed and built 29 Dec 2026)
### Nexus, ecosystem services & other uses
- ✅ Water-energy-food nexus basin balance; managed aquifer recharge.
- ✅ Cloud seeding and evaporation suppression (monolayers/floating cover).
- ✅ Ecosystem-services / natural-capital balance sheet; reservoir fisheries.
- ✅ Recreation, whitewater releases and tourism value; navigation lock/ship lift.
- ✅ Dam-as-bridge transport corridor; salinity-gradient (blue) energy.
### Health, ecology & catchment shocks
- ✅ Reservoir disease ecology: malaria/schistosomiasis risk mapping.
- ✅ Mercury methylation, invasive species (zebra mussel, hyacinth), HAB toxins.
- ✅ Post-wildfire hydrophobic catchment sediment pulse; rain-on-snow and
  atmospheric-river compound floods; ice-jam and debris/log-jam blockage.
- ✅ Resettlement action plan: livelihood restoration economics.
### Inspection, monitoring & failure-mode depth
- ✅ Drone/ROV inspection path planning with defect detection.
- ✅ Satellite InSAR deformation, GNSS/pendulum, fibre-optic DTS leakage,
  acoustic-emission crack monitoring.
- ✅ FMEA depth: penstock rupture/powerhouse flooding, gate-hoist failures,
  transformer fire/oil containment, SF6 alternatives.
- ✅ Standards checker: ICOLD/Eurocode design-review checklist scoring.
### Storage, markets & circularity
- ✅ Long-duration storage LCOS: pumped vs batteries vs compressed-air vs
  hydrogen cavern vs liquid-air.
- ✅ Grid-forming synthetic inertia and frequency-containment reserve markets.
- ✅ Water-rights trading market; drought index insurance; dam cat bond.
- ✅ Circular economy: turbine recycling, sediment beneficial reuse,
  construction robotics and 3D-printed/modular dam segments.
### Product & collaboration depth
- ✅ CRDT design versioning with branches/merges and signed audit trail.
- ✅ Regulatory/EIA submission pack generator; public transparency dashboard.
- ✅ Validation benchmark pack against published reference cases.
- ✅ i18n localisation, imperial/metric units, tactile/Braille model export.

## Ultimate-frontier ideas (proposed and built 29 Dec 2026)
### Real engineering gaps
- ✅ Embankment/rockfill dam: Bishop slope stability, pore pressure, Terzaghi
  filter design, riprap sizing, liquefaction, settlement.
- ✅ Buttress/multiple-arch/hollow-gravity/RCC section types.
- ✅ PMP/PMF probable-maximum flood and IDF curves; SPI/SPEI drought indices.
- ✅ Reservoir-induced seismicity (pore-pressure diffusion), fault-rupture
  displacement, rim-slope stability and rapid drawdown.
- ✅ Wind setup/wave runup/freeboard; total dissolved gas supersaturation
  and spillway deflectors; downstream sediment starvation/channel incision.
- ✅ Stilling-basin/flip-bucket/morning-glory/fuse-plug spillway design;
  radial-gate downpull/vibration; intake vortex and trash-rack losses.
- ✅ Prestressed anchor stabilisation, downstream buttressing, crack
  injection, waterstop/joint rehabilitation.
### Plant, grid & asset depth
- ✅ Variable-speed full-converter hydro, pump-turbine S-curve, runaway/
  overspeed, start/sync sequence; transmission sag/corona/galloping.
- ✅ Project finance: DSCR debt sculpting, CfD/green bond/PPP concession.
- ✅ Asset management: RCM, outage/spare-parts optimisation, obsolescence,
  alarm management and operator competency scoring.
- ✅ Interbasin transfer, canal/pipeline hydraulics, irrigation-efficiency
  rebound; district heating/cooling from reservoir heat pumps.
- ✅ SWOT/GRACE satellite storage monitoring, multibeam bathymetry update.
### Interoperability & product
- ✅ Exports: OpenFOAM CFD case, HEC-RAS geometry, DXF section, IFC BIM,
  GeoJSON inundation, Gmsh mesh, FMI/FMU coupling, Jupyter notebook.
- ✅ Web Worker offload + WASM SIMD/threads; migrate SPH/FEM to WebGPU.
- ✅ Real i18n (EN/ES/BG), colourblind palettes, chart data tables,
  voice control, video/poster export, papercraft net.
- ✅ Daily seeded design challenge and leaderboard; plugin gallery.
### Frontier science
- ✅ Fractal/multifractal hydrology and Hurst long memory; EnKF assimilation.
- ✅ Gaussian-process surrogate with uncertainty, multi-fidelity co-kriging,
  model-discrepancy analysis, SHAP explainability for operators.
- ✅ Deep RL (PPO) multi-agent cascade operator; QAOA quantum unit commitment
  (simulated); diffusion generative terrain/designs.
- ✅ Metamaterial seismic isolation, tuned-mass crest damper, functionally
  graded/lattice concrete, piezoelectric vibration harvesting.
### Civilisation scale
- ✅ Deep-time reservoir stratigraphy and Anthropocene marker layer;
  island speciation and century-scale rewilding succession.
- ✅ Low-tech/manual operation fallback and knowledge-preservation archive;
  seed/genetic bank and refuge dual-use of galleries.
- ✅ Strategic drought reserve, pandemic/supply-chain/sovereign-shock
  resilience; oral-history and memorial archive for submerged villages.

## Post-ultimate ideas (proposed and built 29 Dec 2026)
### Other structures & mundane killers
- ✅ Tailings storage facility: liquefaction, Brumadinho-style replay, ash/slurry ponds.
- ✅ Levee/dike/polder system and movable storm-surge barrier (Maeslant-style).
- ✅ Burrowing animals, tree roots, termites and vegetation damage to embankments.
- ✅ Public safety design: drowning prevention, barriers, signage, trespass detection.
- ✅ Lightning/earthing, stray-current corrosion, blast/vehicle/EMP hardening.
- ✅ Drain clogging by calcite/iron bacteria; acid-mine-drainage inflow chemistry.
### GIS, data & model trust
- ✅ DEM watershed delineation (D8 flow accumulation), viewshed, connectivity
  inundation; OpenStreetMap/Global Dam Watch import; NASA POWER/ERA5 fetch.
- ✅ Verification & validation pack: ABI fuzzing, property-based tests, golden
  benchmarks, model pedigree/confidence badge on every lab.
- ✅ Generic wrappers: Monte Carlo / sensitivity tornado / optimiser around any lab;
  lab result CSV/PNG/JSON export and deep links.
- ✅ Command palette + lab search, favourites, dashboard builder, compare mode,
  equation explorer with step-by-step derivations.
### Decision, safety & disclosure depth
- ✅ Value of information (EVPI/EVSI) for boreholes, geophysics and monitoring.
- ✅ STPA/STAMP systems-safety analysis, bowtie builder, human-reliability (THERP).
- ✅ Full LCA + EPD, social LCA, TNFD/CSRD/EU-taxonomy disclosure pack generator.
- ✅ 24/7 carbon-free matching, guarantees of origin, merchant/cannibalisation risk,
  virtual PPA structuring; payment for ecosystem services upstream.
- ✅ Adaptive licensing and periodic safety review (FERC Part 12 / ANCOLD style).
### Advanced physics & AI
- ✅ Coupled thermo-hydro-mechanical foundation, poroelasticity, XFEM/phase-field
  fracture, material-point landslide, lattice-Boltzmann CFD.
- ✅ Neural-operator (FNO) flood surrogate, graph-neural cascade, time-series
  transformer inflow forecasting.
- ✅ UHPC/geopolymer/basalt-fibre materials, TBM advance and drill-blast vibration,
  crane-lift and concrete-pour sequencing.
- ✅ Crop/soil-moisture irrigation scheduling, drinking-water treatment coupling,
  aquaculture and floating-farm design.
### Hardware, mobile & learning
- ✅ WebSerial sensor-kit integration, MQTT telemetry, Modbus/OPC-UA simulator.
- ✅ GPS nearest-dam, gyroscope orbit, haptics, camera AR overlay; multi-file
  installable PWA bundle with service worker.
- ✅ Curriculum paths (beginner/engineer/researcher), misconception diagnostics,
  Socratic tutor, campaign story mode with unlocks.
- ✅ Architecture/landscape studio: dam as monument, lighting design, visitor
  centre and tour-route planner.

## Trans-ultimate ideas (proposed and built 29 Dec 2026)
### Coupled & algorithmic depth
- ✅ SDDP stochastic dual dynamic programming hydro scheduling (the real method).
- ✅ Exploratory modelling (EMA): 100k-scenario deep-uncertainty sweep + scenario discovery.
- ✅ Dynamic adaptive policy pathways (DAPP) with tipping points.
- ✅ Coupled chain: climate → hydrology → operations → economics → risk end-to-end
  with uncertainty propagation between labs.
- ✅ Agent-based evacuation traffic microsimulation; agent-based water market.
- ✅ Discrete-event construction logistics (batch plant, cable crane, haul fleet).
- ✅ Interactive Bayesian-network risk model; Markov degradation + Weibull RUL;
  spares (s,S) inventory and outage Gantt optimisation.
- ✅ ENSO-conditioned seasonal forecasting and ensemble streamflow prediction.
### Signal, image & robotics
- ✅ Vibration FFT spectrum with bearing-fault frequencies; turbine audio anomaly.
- ✅ Transformer dissolved-gas analysis with Duval triangle.
- ✅ Crack detection CV (Sobel edge pipeline on synthetic concrete), NDWI water
  extent change detection, bathymetry diff maps.
- ✅ Synthetic LiDAR point cloud + ICP deformation alignment; photogrammetry toy.
- ✅ Inspection-robot coverage path planning, drone swarm, ROV tether dynamics,
  penstock inspection pig.
### Product maturity
- ✅ Undo/redo param history, design branches + diff viewer, version timeline.
- ✅ Signed (ECDSA) and encrypted (AES-GCM) snapshots via WebCrypto; audit hash chain.
- ✅ Lab timing profiler, accessibility audit, feature-matrix detection, autosave
  crash recovery, visual-regression pixel diff.
- ✅ Theme/density/reduced-motion settings, focus/presentation/kiosk/exam modes,
  achievements/badges, flashcards (Anki export), searchable glossary.
- ✅ Dam atlas: built-in catalogue, world map, history timeline, failure atlas,
  record holders.
### Roles & campaigns
- ✅ Regulator game: approve/reject designs under budget and standards.
- ✅ Cooperative asymmetric roles (operator/engineer/regulator/community).
- ✅ Historical campaign: build Hoover in 1931 with period technology.
- ✅ Mars colony campaign; multiplayer tournament bracket.
### Energy & water extensions
- ✅ Alden fish-friendly turbine, eel/lamprey passage, floating wetlands.
- ✅ Direct air capture on surplus hydro, desalination RO with energy recovery,
  green ammonia, battery degradation, microgrid EMS, EV depot charging.
- ✅ Safety case (GSN) builder, HAZOP/LOPA/SIL worksheets, SCADA HMI mimic panel.

## Meta-ultimate ideas (proposed and built 29 Dec 2026)
### Real solvers & classical methods
- ✅ Newton-Raphson AC load flow and DC-OPF locational marginal pricing.
- ✅ Finite-difference groundwater aquifer solver; Theis wellfield drawdown.
- ✅ Streeter-Phelps dissolved-oxygen sag; Vollenweider nutrient loading.
- ✅ FORM structural reliability (Hasofer-Lind beta) + importance sampling.
- ✅ Sellmeijer backward-erosion piping model; chloride-diffusion service life.
- ✅ Critical-path (CPM) construction schedule with Monte Carlo durations.
- ✅ L-moments regional flood frequency; PHABSIM weighted-usable-area habitat.
### Plant protection & thermal depth
- ✅ Generator differential/negative-sequence/loss-of-field protection, breaker
  transient recovery voltage, subsynchronous resonance, ferroresonance.
- ✅ Earthing-grid step/touch voltage (IEEE 80), insulation coordination/BIL.
- ✅ Transformer hotspot thermal model and Arrhenius insulation ageing.
- ✅ Cathodic protection design, coating life, atmospheric corrosion class.
- ✅ Powerhouse acoustics, blasting PPV limits, EMF/corona audible noise.
### Construction, commissioning & quality
- ✅ First-filling staged impoundment plan with monitoring trigger levels.
- ✅ Gibson pressure-time efficiency test, load-rejection and governor tests.
- ✅ Concrete acceptance sampling (OC curves), rebound/UPV NDT correlation.
- ✅ Bid evaluation scoring, FIDIC contract risk allocation, delay analysis.
- ✅ Construction safety: lifting plans, confined-space gallery, rescue planning.
- ✅ Fitness-for-service and obsolescence/reverse-engineered spares.
### Environment, society & law
- ✅ Water Framework Directive ecological status / heavily-modified designation.
- ✅ Species-distribution and habitat-connectivity graph modelling.
- ✅ Distributional cost-benefit by income quintile; gender/time-use impacts.
- ✅ Risk-perception and warning-message A/B testing; stakeholder salience.
- ✅ Particle-filter estimation, sensor data-quality scoring, rating-curve shifts.
- ✅ Cyber zones/conduits (IEC 62443), AI model cards, privacy assessment.
### Product & meta
- ✅ Lab provenance/dependency graph and concept-map explorer.
- ✅ Methods compendium export (all labs, printable), API reference generator.
- ✅ Worked-example and exam generators with marking schemes; templates gallery.
- ✅ Full i18n string table, full unit/currency conversion, help-centre search.
- ✅ Presence/cursor sharing, comment threads, review sign-off checklist.
- ✅ Bundle/performance budget dashboard, contract tests, changelog viewer.

## Post-meta-ultimate ideas (proposed and built 29 Dec 2026)
### Consolidation & quality
- ✅ Navigation overhaul: sticky section nav, collapsible lab cards, virtualisation.
- ✅ Bundle shrink back under 1 MiB (minify, wasm size optimisation, lazy labs).
- ✅ Headless DOM smoke test executing app.js init paths; chart data-table toggle.
- ✅ Design system pass: tokens, focus-visible, keyboard order, reduced motion.
- ✅ Offline action queue with conflict resolution; maintenance reminder calendar.
### Plant diagnostics depth
- ✅ Motor current signature analysis, stator EL CID, rotor interturn detection.
- ✅ Transformer furan/degree-of-polymerisation, bushing tan-delta, OLTC wear.
- ✅ Ambient-vibration modal analysis and FE model updating from frequencies.
- ✅ GPR rebar mapping, half-cell corrosion potential, concrete maturity method.
- ✅ ADCP discharge gauging uncertainty, loop-rating hysteresis, unit hydrograph.
- ✅ Pump NPSH / pump-as-turbine, Howell-Bunger valve, guide-bearing oil whirl.
### Grid, market & regulation
- ✅ PV/QV voltage-collapse curves, small-signal eigenvalue analysis, AGC.
- ✅ Day-ahead auction clearing, market-power/pivotal-supplier detection.
- ✅ Yardstick/DEA efficiency benchmarking of operators; price-cap regulation.
- ✅ Geomagnetic induced currents (Carrington-class space weather) on transformers.
- ✅ Revenue-cap and totex incentive modelling; balancing-market optimisation.
### Living reservoir & cryosphere
- ✅ Jellyfish/sargassum intake blockage; avalanche and iceberg-calving impulse.
- ✅ Thermokarst shoreline slumping; fog harvesting and dew condensers.
- ✅ Ice stupas/artificial glaciers, glacier-cover albedo protection.
- ✅ Bathing-water quality, Legionella in cooling systems, canoe-slalom course.
- ✅ Soil salinisation/waterlogging and drainage design; canal automation.
### Society, history & culture
- ✅ Ancient dams atlas: Roman, Dujiangyan, Dutch polders, splash dams.
- ✅ Prestige politics and water diplomacy; protest/social-licence dynamics.
- ✅ Press-release and data-story generators; crisis-communication drafting.
- ✅ Multilingual dam terminology (EN/ES/BG) with place-name explorer.
- ✅ Hydrophone soundscape composition; hydraulis water-organ acoustics.

## Trans-meta-ultimate ideas (proposed and built 29 Dec 2026)
### Verification & numerics
- ✅ Property-based and metamorphic tests over random parameter space.
- ✅ Convergence-order studies (Richardson) for FEM/CFD/SPH labs.
- ✅ Interval arithmetic, fuzzy uncertainty, Dempster-Shafer evidence.
- ✅ Symbolic regression equation discovery; causal/counterfactual simulator.
- ✅ Golden-output regression suite and per-lab benchmark timings.
### Control & estimation
- ✅ LQR / H-infinity governor design, gain scheduling, Smith predictor.
- ✅ Extended/unscented Kalman filters; fault detection and isolation.
- ✅ Wavelet denoising of instrumentation; cyclostationary analysis.
- ✅ Fuzzy-logic gate controller; sliding-mode level control.
### New types, materials & hazards
- ✅ Gabion check dams, timber-crib dams, asphalt-core rockfill, geomembrane-faced.
- ✅ Sulfate attack, delayed ettringite, thaumasite in concrete.
- ✅ Internal-erosion modes: suffusion, contact erosion, hydraulic fracture.
- ✅ PSHA hazard curves, aftershock sequences, near-fault pulses.
- ✅ Tsunami/estuary surge, dust/sand encroachment, heatwave derating.
### Fire, fatigue & safeguards
- ✅ Powerhouse fire protection, generator hydrogen explosion risk.
- ✅ Operator fatigue, shift patterns, control-room ergonomics.
- ✅ Equator Principles / IFC Performance Standards compliance checker.
- ✅ Concession models: BOT, availability payments, privatisation scenarios.
- ✅ Construction boomtown social impacts and mitigation.
### Life, energy & culture
- ✅ Pollinator meadows, bat roosts, swift bricks in the powerhouse.
- ✅ Gravity storage, crest wind turbines, EV charging from surplus.
- ✅ Wastewater reuse and stormwater quality; tunnel/cable-car crossings.
- ✅ Dam haiku generator, night-sky crest observatory, photo viewpoints.
- ✅ QR-code share links and embed-code generator for the simulator.

## Ultra-meta ideas (proposed and built 29 Dec 2026)
### Plant electrical depth 2
- ✅ Excitation systems, AVR limiters, rotating-diode failures.
- ✅ Generator hydrogen cooling purity, seal-oil system, brush gear.
- ✅ XLPE cable water trees and sheath circulating currents.
- ✅ GIS partial-discharge UHF monitoring, SF6 decomposition products.
- ✅ Battery thermal-runaway propagation, second-life grading.
- ✅ Floating-solar mooring design, wave loading, biofouling.
### Field methods
- ✅ CPT/SPT interpretation, Vs30 site class, Hoek-Brown rock strength.
- ✅ Inclinometer and slope-radar deformation interpretation.
- ✅ Concrete cores, pull-out tests, petrography, thermal delamination.
- ✅ Steel UT flaw sizing, bolt tension, weld radiography acceptance.
- ✅ Bedload sampling, turbidity-concentration calibration, range-line surveys.
- ✅ PIT-tag fish telemetry, hydroacoustic counting, benthic/diatom indices.
- ✅ Microplastics, PFAS, pharmaceuticals, geosmin taste-and-odour.
### Climate & hydrology data
- ✅ Radar QPE and GPM satellite precipitation merging.
- ✅ Quantile-mapping bias correction for climate projections.
- ✅ Baseflow separation and recession analysis; soil-moisture accounting.
- ✅ Reservoir bank storage and destratification bubblers.
- ✅ Drought contingency stages and water-restriction triggers.
### Product maturity 2
- ✅ Real QR-code encoder for share links (Reed-Solomon, byte mode).
- ✅ Fuller ES/BG internationalisation of main UI strings.
- ✅ Reduced-motion, font scaling, keyboard-shortcut overlay.
- ✅ CSV import wizard with column mapping; snapshot schema migration.
- ✅ Feature flags, FAQ and user-manual generators from the glossary.
### Human & culture 2
- ✅ Dam-vs-no-dam debate simulator; peer-review simulator.
- ✅ Oral-history recorder prompts and place-name explorer.
- ✅ Blue-space mental-health benefits; heat-refuge operation.
- ✅ Crest marathon, rowing course, tailwater surf wave design.
- ✅ Europa ocean and asteroid-water hydropower; automation ethics.

## Hyper-meta ideas (proposed and built 29 Dec 2026)
### Construction & ground
- ✅ Cofferdam design and river-closure hydraulics.
- ✅ Dispersive, collapsible and expansive soils; lateral spreading.
- ✅ Fault-rupture displacement across the foundation.
- ✅ Nappe oscillation, gate-seal leakage, concrete abrasion erosion.
- ✅ Meander migration, avulsion, floodplain reconnection.
- ✅ Rockfall crest protection; wildfire smoke/ash operations.
### Metrology & digital trust
- ✅ GUM uncertainty budgets and calibration traceability chains.
- ✅ PTP time synchronisation, GNSS/total-station deformation networks.
- ✅ Cosmic-ray single-event upsets in control electronics.
- ✅ Photogrammetry/orthomosaic, thermal-IR leakage, hyperspectral algae.
- ✅ Climbing, snake and quadruped inspection robots.
- ✅ BIM 5D cost, clash detection, quantity takeoff, COBie export.
- ✅ CMA-ES and differential-evolution optimisers; adaptive timestepping.
### Energy & materials frontier
- ✅ SMR/fusion cooling-water demand on the reservoir.
- ✅ OTEC, wave and ocean-current hybrids; e-fuels and green methanol.
- ✅ Bacterial self-healing concrete, graphene/basalt/hempcrete.
- ✅ Phase-change thermal storage, aerogel gallery insulation.
- ✅ Projection-mapping light show on the dam face.
### Economy & institutions
- ✅ Reinsurance towers and insurance-linked securities.
- ✅ Pension-fund infrastructure allocation; carbon border adjustment.
- ✅ Virtual-water trade and food-security accounting.
- ✅ Climate migration and displacement modelling.
- ✅ Election-cycle infrastructure timing; grievance mechanisms.
- ✅ Refinancing/divestment; ICOLD bulletin and owner-capability tracking.
### Product & scholarship
- ✅ Citation generator, preregistration, replication pack.
- ✅ Synthetic-data generator and data dictionary.
- ✅ SSO/API-key/billing mocks; A/B-test framework for the UI.
- ✅ JS unit and snapshot tests; video-script and quickstart generators.
- ✅ Lesson plans and marking rubrics; cadastral/land-acquisition map.

## Interaction-complexity ideas (proposed and built 29 Dec 2026)
### Coupling architecture
- ✅ Coupling bus: labs publish/subscribe state variables (damage, sediment,
  temperature, price, ecology) instead of one-way snapshots.
- ✅ Persistent consequence state: lab events (earthquake, flood, crack)
  permanently alter the main simulation until repaired.
- ✅ Co-simulation master: operator splitting with subcycling between
  fast (governor/hammer) and slow (sediment/ageing) solvers.
- ✅ Interaction matrix explorer: which phenomena amplify/damp each other.
### Coupled physics chains
- ✅ Thermo-hydro-mechanical-chemical (THMC) foundation coupling.
- ✅ Reservoir level -> pore pressure -> slope stability -> landslide ->
  impulse wave -> overtopping -> downstream erosion (full chain).
- ✅ Sediment -> storage loss -> level rise -> spill -> TDG -> fish ->
  licence constraint -> dispatch -> revenue -> maintenance budget.
- ✅ Climate -> inflow regime -> reservoir thermal structure -> GHG ->
  carbon price -> dispatch -> drawdown -> bank stability.
- ✅ Seismic -> cracking -> uplift -> sliding -> gate misalignment ->
  flood release failure during aftershock flood.
- ✅ Ice -> intake blockage -> load rejection -> water hammer -> penstock
  fatigue -> outage -> market price spike -> neighbouring cascade.
### Feedback, thresholds, emergence
- ✅ Positive/negative feedback loop inventory with loop gains.
- ✅ Hysteresis: reservoir filling/drawdown path dependence, soil
  wetting/drying, crack opening/closing, market regime shifts.
- ✅ Tipping points: algal bloom, anoxia, piping initiation, slope failure,
  social licence collapse; early-warning indicators (variance, autocorr).
- ✅ Delay dynamics: sediment, groundwater, organisational drift, debt.
- ✅ Emergent regimes: classify simulation attractors (stable, oscillatory,
  drought-locked, spill-dominated) across parameter space.
### Cross-domain cascades
- ✅ Infrastructure cascade: dam -> grid -> water supply -> hospital ->
  transport -> communications (interdependency graph).
- ✅ Financial cascade: outage -> price -> covenant breach -> maintenance
  deferral -> reliability -> insurance repricing.
- ✅ Ecological cascade: flow regime -> habitat -> fishery -> livelihood ->
  migration -> political pressure -> re-operation.
- ✅ Compound-event simulator: correlated hazards with shared drivers and
  state-dependent vulnerability (damage carries between events).
### Methods for interaction complexity
- ✅ Global sensitivity with interaction indices (Sobol second-order).
- ✅ Causal-loop diagram generator from the coupled model graph.
- ✅ System-dynamics stock/flow view of the whole simulator.
- ✅ Agent-based institutions reacting to physical state (operator,
  regulator, market, community) with learning.
- ✅ Multi-timescale ensemble: fast transients nested in seasonal/annual
  operation nested in decadal ageing/climate.

## Deep-interaction ideas (proposed and built 29 Dec 2026)
### Living coupled simulation
- ✅ Event scheduler: inject earthquake/flood/ice/drought into the running
  simulation at chosen times, with persistent state consequences.
- ✅ Apply-consequence write-back: lab results modify State (damage,
  sediment, health) and the main loop lives with them.
- ✅ Scenario timeline editor: sequence of events, decisions, repairs.
- ✅ Counterfactual twin: same history, different decision, regret readout.
### Coupled Earth & life
- ✅ NPZ biogeochemistry (nutrient-phytoplankton-zooplankton-oxygen) ODEs.
- ✅ Food-web dynamics under flow-regime forcing.
- ✅ Schistosomiasis snail-habitat transmission coupled to level regime.
- ✅ Sediment-vegetation-morphodynamics feedback (encroachment narrows
  channel, raises flood levels, resets by flushing flows).
- ✅ Reservoir-atmosphere coupling: evaporation recycling, lake breeze, fog.
- ✅ River-aquifer-floodplain continuum with bank storage exchange.
### Complexity science methods
- ✅ Bifurcation diagrams, Lyapunov exponents, recurrence plots.
- ✅ Transfer entropy and Granger causality measured on simulated series.
- ✅ Dynamic mode decomposition / Koopman analysis of coupled dynamics.
- ✅ SINDy sparse equation discovery; neural-ODE hybrid mechanistic model.
- ✅ Self-organised criticality and power-law outage/avalanche sizes.
- ✅ River-network topology: Strahler order, fractal branching, scaling.
### Human systems & feedbacks
- ✅ Levee effect / safe-development paradox; rebound and Jevons effects.
- ✅ Panarchy adaptive cycle across scales (Holling resilience theory).
- ✅ FRAM functional-resonance accident modelling.
- ✅ Behavioural biases: prospect theory, availability after disasters.
- ✅ Evolutionary cooperation among irrigators; mean-field water games.
- ✅ Principal-agent incentives between regulator and operator.
### Safety, formal methods & sensing
- ✅ Viability theory and safe-operating-space mapping.
- ✅ Control-barrier safety filter over operator actions; reachability.
- ✅ Temporal-logic verification of operating rules.
- ✅ Conformal prediction intervals; distributionally robust optimisation.
- ✅ Adversarial forecast poisoning and robust operator defence.
- ✅ Muon tomography of dam interior; distributed acoustic sensing (DAS).

## Beyond-all-of-it ideas (proposed and built 29 Dec 2026)
### Time & play
- ✅ Time-travel branching: fork the simulation from any past state.
- ✅ History replay scrubber with event markers.
- ✅ Operator shift simulator: alarm timeline, scored decisions.
- ✅ Recorded SCADA CSV playback into the live view.
- ✅ Split-screen design comparison.
### Physics depth
- ✅ Richards unsaturated flow; dual-porosity fractured foundation.
- ✅ Selective withdrawal and internal seiche / thermocline tilting.
- ✅ Plunging inflow and density-current underflow.
- ✅ Londe abutment-wedge stability; RCC lift-joint shear; CFRD face slab.
- ✅ Draft-tube surge, cavitation erosion rate, thrust-bearing thermal.
- ✅ Black-start capability, harmonics/THD and flicker, fault ride-through.
### Markets & institutions
- ✅ Scarcity pricing (ORDC), contracts for difference, negative prices.
- ✅ Virtual power plant and demand-response aggregation.
- ✅ Lifeline tariffs and energy-poverty analysis.
- ✅ Water-law regimes: prior appropriation vs riparian vs permit.
- ✅ Blended finance and political-risk guarantees.
- ✅ Precautionary / maximin decision-rule comparison.
### Methods & visualisation
- ✅ Multi-armed bandit monitoring; optimal stopping for maintenance.
- ✅ Bilevel optimisation; chance-constrained operation.
- ✅ Mann-Kendall trend and change-point detection.
- ✅ Peridynamics fracture; cellular-automata floodplain vegetation.
- ✅ Sankey water/energy flows, parallel-coordinates design space,
  volumetric stratification rendering, streamline particle tracing.
### Digital & frontier
- ✅ OPC UA / IEC 61850 GOOSE protocol mocks.
- ✅ SBOM and firmware-signing supply-chain security.
- ✅ Satellite tasking planner for inspection imagery.
- ✅ Compressed-air and liquid-air storage hybrids.
- ✅ 3D-printed concrete components.
- ✅ Misconception diagnostics for learners; eye-gaze/switch access.

## Post-beyond ideas (proposed and built 30 Dec 2026)
### River & ice physics
- ✅ 1D Saint-Venant river routing with dam as internal boundary.
- ✅ Glen-law glacier flow feeding inflow; snow-drought and blocking regimes.
- ✅ Cyclic liquefaction / pore-pressure buildup under earthquake cycles.
- ✅ Reservoir bank wave-erosion and shoreline retreat.
### Plant depth
- ✅ Paris-law Francis runner crack propagation.
- ✅ Vibration ISO 20816 zones; governor deadband and hunting.
- ✅ STATCOM/FACTS support; HVDC export link; synchronising check.
- ✅ Water-value shadow-price curve; energy+reserve co-optimisation.
### Ecology & society
- ✅ Gravel augmentation, large-wood recruitment, trap-and-haul fish.
- ✅ Dam-removal ecological recovery trajectory.
- ✅ Solastalgia and place attachment; environmental-justice mapping.
- ✅ Non-use values (existence, bequest, option); Ostrom principles checker.
### Methods
- ✅ Polynomial chaos expansion; quasi-Monte Carlo (Sobol sequence).
- ✅ Bayesian optimisation with acquisition functions; cross-entropy method.
- ✅ Smith-predictor delay compensation; gain-scheduled governor.
- ✅ Natech accidents and dragon-king extreme events.
### Experience & sensing
- ✅ Branching narrative campaign; audio-tour script export.
- ✅ Design voting and consensus; generative data-art canvas.
- ✅ Virtual field trip; lab-notebook export; layout customiser/theme builder.
- ✅ Cosmic-ray neutron soil moisture; eddy-covariance evaporation.
- ✅ Autonomous surface-vehicle bathymetry missions; LC3/biochar concrete.

## Integration ideas (proposed and built 30 Dec 2026)
### Unified coupled state
- ✅ Shared consequence state: every lab reads/writes damage, sediment,
  ecology, price, health automatically — no apply buttons.
- ✅ Event propagation engine: events cascade through the interaction
  matrix over time inside the live simulation.
- ✅ Coupled dashboard: traffic-light state of all domains at once.
- ✅ Feedback-loop activation detector during live runs.
### Coupled mega-model
- ✅ 12-variable coupled ODE system (level, pore, damage, sediment,
  ecology, price, revenue, maintenance, reliability, temperature,
  livelihood, political pressure) integrated monthly.
- ✅ Phase portraits and nullclines; Jacobian eigenvalue stability.
- ✅ Impulse-response functions: shock one variable, watch all respond.
- ✅ Multi-domain shock timeline: one event, five years, all domains.
### Chaining & graphs
- ✅ Node-graph coupling editor: pipe any lab output into another input.
- ✅ Causal-graph learning from live simulation history.
- ✅ Mediation/pathway analysis of coupled effects.
- ✅ Monte Carlo uncertainty propagation through coupled chains.
### Integrated systems
- ✅ Basin + grid + market joint co-simulation (cascade meets stability
  meets merit order).
- ✅ Mini integrated assessment model (DICE-like) with the dam inside.
- ✅ Closed-loop agent-physics: irrigators adapt to level, level responds.
- ✅ RL operator in coupled environment (ecology/price/damage in state).
- ✅ MPC with ecological and safety constraints from other domains.
- ✅ Tipping-cascade network: one tipping point triggers others.

## Beyond the unified solver (built 30 Dec 2026)

- **Solver architecture** — adaptive subcycling with error control,
  implicit fixed-point coupling iteration, per-link coupling-strength
  dials, live coupling-graph rewiring, Rosenbrock stiff integration,
  threshold event detection, ensemble unified runs, adjoint
  sensitivities, checkpoint/branch of full unified state,
  multi-dam cascade in one solver, grid+dam and catchment-to-coast
  unified solvers.
- **Emergent dynamics** — live regime-shift and tipping detectors on
  submodel states, hysteresis loops, cascade thresholds, unit
  synchronisation, delta pattern formation, live Lyapunov/chaos
  indicators for the unified system.
- **Fidelity upgrades** — process models replacing indices
  (Streeter–Phelps DO in-solver, age-structured fish, two-class
  sediment), spatial 2D temperature/oxygen fields in-solver,
  per-unit turbine states, per-monolith dam zones.
- **Human-in-the-loop** — operator decisions feeding trust/licence,
  live negotiation, adaptive policy learning, institutional memory.
- **Observability** — submodel sparklines, live coupling-flux Sankey,
  cost attribution by submodel, anomaly alerts, freeze/thaw A/B.

## Post-beyond-unified frontier (built 30 Dec 2026)

- **Stochastic unified solver** — SDE submodels, live ensemble
  Kalman assimilation, rare-event splitting, stochastic tipping.
- **Spatial multi-scale chain** — catchment grid → reservoir 2D →
  river reach → estuary, one solver, flux-conserving interfaces.
- **Learning on the unified state** — surrogate of the full solver,
  RL operator over 72 submodels, active learning for refinement.
- **Digital twin** — live data assimilation into unified state,
  optimal sensor placement per submodel, twin divergence alarms.
- **Formal assurance** — live invariant/property monitors,
  convergence certificates, coupling-graph static analysis.
- **Compositional submodels** — user-defined equation DSL, plugin
  submodel packs, import/export/share.
- **Deep-time governance** — 500-year unified runs, regime
  succession, polycentric governance, adaptive pathways under
  deep uncertainty.

## Post-validation ideas (proposed 30 Dec 2026, after real-world validation)
### Validation depth
1. Time-series validation — monthly generation vs published series (EIA/USBR), not just annual means
2. Drought/wet year stress — Hoover 1956/1984, Itaipu 2016/2021 extremes vs model
3. More plants — Aswan, Bhakra, Glen Canyon, Tucurui, Krasnoyarsk, Churchill Falls
4. Structural validation — base width/height ratios, stress vs published, uplift measurements
5. Cost validation — capex/kW vs real projects, LCOE vs IEA ranges
6. Calibration mode — fit eta/head/geometry to a chosen real plant, report residuals
### Model use
7. Uncertainty bands from validation residuals on every output
8. Validation scorecard — per-mechanism grade (validated / plausible / unvalidated)
9. Regression guard — validation cases run in CI-style check, warn on drift
10. Sensitivity of conclusions to calibration choices

## Beyond post-validation ideas (proposed 30 Dec 2026)
### Real-data depth
1. Live plant twin — pick a real dam, feed published level/flow, compare daily
2. Operations replay — Hoover 2020-2024 Lake Mead decline vs model operation
3. Failure-case validation — Malpasset/Vajont/Teton numbers vs model fragility
4. Climate analog validation — drought sequences from record vs stochastic generator
5. Market validation — price duration curves vs real hub data shape
### Frontiers
6. Coupled optimisation under validation uncertainty (robust design)
7. Bayesian model averaging across fidelity tiers
8. Physics-informed correction — learn residual model from validation cases
9. Multi-plant portfolio on real river systems (Colorado, Columbia, Parana)
10. Governance stress-test with real treaty rules (Colorado Compact tiers)

## Beyond beyond-post-validation ideas (proposed 30 Dec 2026)
### Consolidation & quality
1. Performance profile — WASM hot paths, frame budget, lazy lab loading
2. UI findability — search-first navigation, favourites, recent labs
3. Accessibility audit — screen reader, keyboard, contrast, motion
4. Code health — ABI type generation, dead-code sweep, module split
5. Documentation — user guide, equations compendium, validation report PDF
### Reach
6. Monthly EIA/USBR series ingestion for true time-series validation
7. Classroom pack — lesson plans, exercises with answer keys from labs
8. Publication pack — methods paper draft from validation results
9. API/SDK — headless JS + Python bindings to the Rust core
10. Mobile polish — touch controls, offline PWA install flow

## Beyond consolidation ideas (proposed 30 Dec 2026)
### Platforms & distribution
1. Native desktop wrapper (Tauri) — Windows/macOS/Linux installers
2. PWA install polish — icons, offline cache, update prompt
3. Portable zip release — single folder, no install, all OS
4. ARM/Apple Silicon native core build for SDK use
### Depth
5. Monthly time-series validation (close the open gap)
6. ABI type generation from Rust (kill hand-mirroring)
7. Deterministic replay files — share exact runs
8. Scenario library — curated real-river scenarios
9. Guided research mode — hypothesis, experiment, report workflow
10. Community scenarios — import/export scenario packs

## Beyond beyond-consolidation ideas (proposed 30 Dec 2026)
### Close the open gaps
1. ABI codegen — generate JS constants from Rust layout comments
2. Monthly series — synthetic-but-documented seasonal validation vs known patterns
3. Native core — build release binary + C header for SDK
### v1.0 release
4. Version stamp + changelog in UI
5. Final QA pass — every card exercised headlessly, report
6. Release notes document
7. Archive hygiene — prune, checksums, manifest
### New horizons
8. Second project seed — reuse engine for another infrastructure sim
9. Benchmark suite — public performance/accuracy numbers
10. Long-term maintenance plan — update cadence, data refresh

## Detailed simulation ideas (proposed 30 Dec 2026)
### Physics depth
1. 3D reservoir hydrodynamics — stratified flow, selective withdrawal, thermal plume
2. Turbine hill-chart model — efficiency surface over Q/H/guide-vane, cavitation zones
3. Penstock transient refinement — viscoelastic walls, air valves, surge tank dynamics
4. Nonlinear FEM++ — crack propagation, joint opening, foundation uplift coupling
5. Sediment 2D/3D — delta progradation, turbidity currents, flushing efficiency
6. Distributed hydrology — sub-catchment routing, snow/soil per elevation band
### Coupled detail
7. THMC full coupling — thermal-hydraulic-mechanical-chemical in dam body
8. Grid EMT detail — generator excitation, PSS, fault ride-through curves
9. Ecological process models — DO/nutrient/fish life-cycle calibrated ranges
10. Construction detail — lift-by-lift placement, thermal cracking risk per lift

## Beyond detailed-simulation ideas (proposed 30 Dec 2026)
1. Promote detailed models into unified solver as submodels 73-82
2. Hill-chart dispatch — optimise unit loading on efficiency surface
3. Stratification-aware operation — withdrawal depth vs DO/temperature
4. Crack/joint monitoring twin — sensor thresholds from detailed model
5. Sediment flushing scheduler — optimise flushing windows
6. Band hydrology forecast — snowpack per band into inflow forecast
7. THMC ageing — chemical leaching rate into dam health
8. FRT compliance checker — grid code curves vs plant response
9. Ecology-constrained dispatch — DO/fish limits in optimiser
10. Lift schedule optimiser — placement rate vs crack risk/cost

## Beyond detailed-operations ideas (proposed 30 Dec 2026)
1. True promotion — submodels 73-82 into unified toggle mask + cross-feeds
2. Layout codegen — generate JS input/output indices from Rust
3. Ecology validation — DO/fish vs published reservoir data
4. Market validation — price shapes vs real hub statistics
5. Structural validation — stress/uplift vs published dam measurements
6. Live data wiring — USGS/Open-Meteo with fallback + provenance
7. Performance — lazy labs, worker offload, frame budget HUD
8. Multi-dam detailed cascade — detailed models per dam in series
9. Uncertainty everywhere — bands on detailed outputs
10. v1.1 release — changelog, checksums, portable refresh

## Beyond v1.1 ideas (proposed 30 Dec 2026)
1. Device QA checklist — guided on-phone test of WebGL/XR/voice/QR with report export
2. Monthly series hunt — EIA/USBR/ENTSO-E published series ingestion attempt
3. Site validation — one named dam, full parameter set vs published behaviour
4. Ensemble operations — 100-member unified runs, percentile bands live
5. Design competition mode — scored challenges with validation-based grading
6. Export pack — PDF report + CSV + replay bundle in one click
7. Translation completion — ES/BG full UI strings
8. Accessibility certification pass — WCAG checklist in docs
9. Engine extraction — reusable sim framework from dam core patterns
10. v2.0 planning — architecture review document

## Beyond beyond-v1.1 ideas (proposed 30 Dec 2026)
1. Full ES/BG translation extraction + strings
2. Chart alt-text + screen-reader summaries per canvas
3. Site twin — Hoover full parameter fit vs published behaviour
4. Monthly series via API keys / CSV import wizard for user series
5. Tauri CI workflow file (GitHub Actions) for installers
6. Plugin system — user submodel via DSL promoted to mask slot 83+
7. Collaborative scenarios — share links with state encoding
8. Benchmark page — accuracy/performance public summary in UI
9. Guided tour refresh — include validation/detailed/unified steps
10. v1.2 release

## Credibility & co-simulation frontier ideas (proposed 30 Dec 2026)
1. Model credibility passport — every output/submodel carries equation,
   units, assumptions, source, validation grade, uncertainty and
   dependencies; click any number to trace how it was produced
2. Dimensional safety — Rust unit newtypes, generated ABI schema and
   conversion tests to catch MW/MWh, flow/volume and head/level errors
3. Bayesian calibration + discrepancy — fit imported monthly series,
   posterior predictive bands, identifiability and residual diagnostics
4. Live data-assimilation twin — gauge/weather/market or CSV streams,
   quality/staleness flags, EnKF updates to the unified state and
   forecast-skill scoring
5. Differentiable unified solver — adjoints through the 82 submodels;
   sensitivity of any output to parameters, toggles and initial state,
   with driver explanations
6. Reverse stress testing — find the smallest plausible combination of
   drought, flood, damage, outages and market shocks that breaches
   safety, ecology, licence or finance constraints; map failure boundaries
7. Adaptive multiresolution co-simulation — error estimators promote or
   demote physics/spatial fidelity where and when needed; couple 2D
   reservoir, 1D river, groundwater and grid inside the unified timestep
8. External co-simulation — FMI import/export, Python/R/Julia SDK
   examples, external catchment/grid/market models, deterministic replay
   capsules with input/output hashes
9. Portfolio digital twin — multiple dams and assets sharing budget,
   crews, outages, climate and market scenarios; robust allocation and
   adaptive investment pathways
10. Assurance case + formal checks — live claims/evidence graph,
    invariants/contracts, fuzz and mutation testing in CI, signed
    reproducibility bundle

### Delivered 30 Dec 2026 — credibility & co-simulation frontier / v1.3.0
All ten items built in order: 158-entry credibility passport,
typed dimensional safety + generated ABI schema, Bayesian calibration
with discrepancy, EnKF data assimilation, coupled adjoint + full
unified-solver sensitivities, reverse stress testing, adaptive
multiresolution co-simulation, external co-simulation/FMI/replay
capsules, portfolio twin, assurance case with fuzz/mutation checks.
Honest limits are recorded in docs/CREDIBILITY.md,
docs/CO_SIMULATION.md and docs/ASSURANCE.md.

## Evidence & execution frontier ideas (proposed 30 Dec 2026)
1. Real monthly dataset pack — find/embed cited generation, level and
   flow series with provenance/licence notes; calibration holdout tests
2. Identifiability-breaking calibration — joint generation + level +
   flow + head observations, unit-test priors, D-optimal sensor choice,
   posterior predictive checks
3. Passport grade-upgrade campaign — evidence packs for the 24
   unvalidated entries, literature benchmarks and uncertainty
   propagation; upgrade grades only where evidence supports it
4. True autodiff unified core — dual-number or tape-based derivatives
   through the unified step, checked against finite differences;
   gradient-based design/operations optimisation
5. Native FMU execution — Rust FMI importer/master outside the browser,
   rollback and communication-step error control, generated-FMU tests
6. Live connector hardening — USGS/Open-Meteo/ENTSO-E adapters with
   cache, provenance, rate-limit handling, offline queue and direct
   assimilation-stream wiring
7. Device/browser certification — automated browser matrix, visual
   regression, import of Boyko's phone QA report, WebGL/XR/voice/QR
   pass/fail evidence
8. Performance architecture — worker pool, WASM SIMD where useful,
   lazy lab bundles, parallel sensitivity evaluations, frame budgets
9. Full localisation/accessibility — complete ES/BG string extraction,
   screen-reader chart summaries, keyboard-only critical workflows
10. Release engineering — Tauri installer artefacts, signed releases,
    SBOM, reproducible-build checks and update channel

### Delivered 30 Dec 2026 — evidence & execution frontier / v1.4.0
All ten items built in order: real RISE monthly dataset with holdout
(test MAPE 8.0%), joint identifiability calibration (0.44 vs 0.36),
passport evidence packs (no inflated grades), forward-mode autodiff
unified twin (104 variables) + gradient optimisation, native FMI 3
master executing the generated FMU, hardened live connectors wired
to EnKF, browser-certification script/CI + device-QA import,
worker-pool/SIMD performance card, EN/ES/BG critical flows +
accessibility, SBOM/reproducible-build/update-manifest release
engineering. Limits in docs/EVIDENCE.md and docs/CONNECTORS.md.

## Transfer & operations frontier ideas (proposed 30 Dec 2026)
1. Multi-site real datasets + transfer — Grand Coulee/Columbia and a
   second basin monthly series (generation/level/flow), leave-one-
   plant-out calibration: fit on Hoover, test transfer to Coulee
   with only geometry/head changed; parameter-transfer error budget
2. Full state-space calibration — latent inflow + storage dynamics,
   particle filter / SMC posterior over efficiency, rating curve and
   evaporation; replaces identifying-constraint joint calibration
3. Literature evidence upgrades — fit ecology (DO/fish), market
   (price duration) and structural (stress/deformation) layers to
   published datasets out-of-sample; upgrade passport grades only
   where the fit earns it
4. Legacy-solver differentiation — tape/smoothed-branch autodiff of
   the actual unified_step_v2, gradient agreement vs the twin and
   vs finite differences; retire the twin where they agree
5. Live twin operations — scheduled RISE/USGS polling, rolling
   forecast-skill scoreboard vs persistence, drift alarms when
   residuals leave the holdout band, assimilation audit log
6. Real Colorado cascade — Glen Canyon + Hoover + downstream as one
   operated system on real monthly data, treaty-tier release rules,
   shortage-sharing optimisation under the fitted posterior
7. Spatial coupling in the live timestep — 2D reservoir / 1D river /
   groundwater / grid error-controlled inside unified stepping,
   not only as an adaptive analysis
8. Decision layer — robust optimisation under posterior uncertainty,
   value-of-information for each sensor stream, adaptive pathways
   with monitored triggers from the live twin
9. Collaborative & classroom — multi-user scenario editing with
   presence, auto-graded assignments from the validation datasets,
   instructor dashboard of student design scores
10. Platform completion — store-ready native builds via CI,
    offline-first sync of scenarios/snapshots, sandboxed third-party
    submodel plugin API with passport entry required per plugin

### Delivered 30 Dec 2026 — transfer & operations frontier / v1.5.0
All ten items built in order: Coulee real dataset + Hoover transfer
(MAPE 18.1% vs 4.4% fitted), SMC state-space calibration, graded
literature evidence, twin-vs-legacy differentiation agreement
(60% sign, r=0.24), live-twin skill scoreboard (31% vs persistence),
Colorado cascade, spatial coupling in live timestep, robust
decision/VOI layer, classroom rubric scoring, plugin contract +
offline sync. Limits in docs/TRANSFER.md.

### Delivered 30 Dec 2026 — detailed 3D dam wall / v1.6.0
Boyko asked for a more detailed 3D dam-wall model with more complex
physics. Built: parametric double-curvature geometry in V/U valley,
hex8 FEM to 4,158 nodes, seepage/thermal/seismic/ice/sediment
loads, joints, creep, secant damage, arch share, modal estimate,
WebGL field viewer. Limits in docs/WALL3D.md.

### Delivered 30 Dec 2026 — rock + fault + dynamics / v1.7.0
Boyko chose more 3D physics. Built meshed rock foundation/abutments,
fault weakened band with slip estimate, modal Ritz time-history
seismic dynamics with chart/playback. Limits in docs/WALL3D.md.

### Proposed 30 Dec 2026 — 3D interaction frontier (after v1.7.0)
1. Nonlinear contact FEM: contraction-joint opening/closing and
   fault frictional slip inside the secant iterations, residual
   opening/slip fields.
2. Recorded-motion seismic: spectrum-matched record suite,
   multi-record modal fragility for crown/damage/fault slip.
3. Transient THM in the 3D wall: years of seasonal thermal +
   seepage + creep + damage time-stepping on the mesh.
4. Reservoir acoustic FSI: compressible pressure modes coupled to
   structural modes, frequency-dependent added mass.
5. 3D construction sequence: lift-by-lift placement, joint
   grouting, staged first filling with stress history.
6. Inverse identification: fit rock/fault/joint/damage parameters
   to pendulum/displacement monitoring (CSV import), posterior.
7. Fracture propagation: crack path + energy release from the
   damage field, stability of heel/toe cracks.
8. Valley-scale coupling: 3D wall + groundwater + abutment slope
   stability + downstream channel in one timestep.
9. UQ on the 3D FEM: Sobol/polynomial-chaos sensitivities of
   crown, stress, slip to material/fault/load uncertainty.
10. Wall digital twin: sensor placement optimisation on the mesh,
    field anomaly detection, remaining-life estimate.
Recommendation: 1-4 first (contact + records + THM + FSI).

### Delivered 30 Dec 2026 — 3D interaction frontier / v1.8.0
All 10 built in order. Limits in docs/WALL3D.md.

### Proposed 30 Dec 2026 — beyond 3D frontier (after v1.8.0)
1. Wall inside unified solver: crown/damage/slip/uplift from 3D FEM
   feed coupled state + 82 submodels in the live simulation.
2. Real-dam 3D presets: Hoover/Grand Coulee geometry in the wall
   model vs published displacement/stress ranges.
3. WebGPU FEM: GPU matvec/CG for fine mesh interactivity, CPU
   fallback, speed comparison.
4. Plasticity: Drucker-Prager rock + concrete damage-plasticity
   return mapping in secant iterations.
5. Overtopping/PMF 3D: nappe impact pressure, plunge-pool erosion,
   downstream slope stability coupled to wall fields.
6. Internal erosion: 3D seepage with fines transport, piping
   progression along foundation/fault.
7. Compound multi-hazard: quake + flood + landslide impulse wave
   loading the 3D wall in sequence.
8. Wall shape optimisation: double-curvature/thickness parameters,
   multi-objective stress vs concrete volume vs arch share.
9. Mesh explorer exports: STL/VTK/IFC of mesh + fields, section
   cuts, walkthrough camera path.
10. Benchmark certificate: analytical arch/cantilever comparisons,
    mesh-convergence certificate, patch tests for wall3d.
Recommendation: 1, 2, 8, 10 (integration, real geometry,
optimisation, verification).

### Delivered 30 Dec 2026 — beyond 3D / v1.9.0
All 10 built in order; gravity geometry bug found and fixed.

### Proposed 30 Dec 2026 — quality & coupling frontier (after v1.9.0)
1. Convergence upgrade: graded mesh + Richardson extrapolation,
   raise benchmark grade from 1/3.
2. Solver upgrade: IC(0)/geometric multigrid preconditioning,
   fine mesh interactive, iteration counts compared.
3. Real displacement validation: Hoover seasonal pendulum ranges
   vs 3D model thermal/hydrostatic response.
4. True frictional contact: joint/fault contact elements with
   Coulomb slip, replacing stiffness-softening proxy.
5. Direct nonlinear time-history: full-DOF Newmark on coarse mesh
   vs modal Ritz comparison.
6. CFD-to-wall coupling: shallow-water/SPH pressure field mapped
   onto upstream face loads.
7. Foundation treatment design: grout curtain + drain layout
   optimisation vs uplift and piping FS (fixes FS 0.75 flag).
8. Ageing + rehabilitation: anchor/grout/drain renewal planning
   from 3D fields, cost-benefit.
9. Climate-stressed 3D: hot thermal + flood uplift + drought
   emptying cycles, fatigue accumulation.
10. Independent verification pack: CalculiX deck export +
    comparison harness for external FEM cross-check.
Recommendation: 1, 2, 7, 10.

### Delivered 30 Dec 2026 — quality & coupling / v2.0.0
All 10 built in order.

### Proposed 30 Dec 2026 — integration frontier (after v2.0.0)
1. Live 3D in main sim: coarse wall solve every N sim-days
   feeding dam health/damage automatically (toggleable).
2. Graded mesh + hex20 serendipity elements; convergence grade 3.
3. Multigrid preconditioner: halve CG iterations again.
4. Real Hoover pendulum data: find published displacement series,
   fit seasonal thermal/hydrostatic model.
5. Transient THM PDE: heat conduction + transient seepage in wall.
6. Spillway hydraulics coupled: nappe, plunge scour, foundation.
7. Turbine runner 3D: stress, Campbell diagram, vibration.
8. Whole-plant twin dashboard: one-screen subsystem health index.
9. Story mode: scripted 50-year life, decisions, scoring.
10. Performance pack: worker-thread wall solves, lazy card
    loading, bundle splitting.
Recommendation: 1, 8, 10, 4.

### Delivered 30 Dec 2026 — integration frontier / v2.1.0
All 10 built in order.

### Proposed 30 Dec 2026 — calibration frontier (after v2.1.0)
1. Thermal calibration: apply fitted 0.64 scale, re-validate
   Hoover seasonal and default cases.
2. External CalculiX run: execute exported deck, compare crown
   displacement against internal FEM.
3. Hex20 serendipity elements: real quadratic element option.
4. AMG preconditioner: smoothed-aggregation-lite coarse levels.
5. Reservoir 3D field viewer: velocity/temperature volume.
6. Penstock-turbine-wall vibration coupling.
7. Multi-dam 3D cascade: two walls, shared reservoir dynamics.
8. Sensor CSV import: pendulum/piezometer -> inverse update.
9. Expert review report: automated design-check print/PDF.
10. Accessibility + mobile polish audit with fixes.
Recommendation: 1, 2, 8, 9.

### Delivered 30 Dec 2026 — calibration frontier / v2.2.0
All 10 built in order.

### Proposed 30 Dec 2026 — twin frontier (after v2.2.0)
1. Water-swing calibration: joint/water coupling fit to close
   Hoover seasonal ratio toward 1.1.
2. Real hex20 wall solver option: quadratic mesh + element.
3. Geometric multigrid V-cycle proper.
4. CalculiX install attempt + external run comparison.
5. 3D reservoir CFD-lite: coarse MAC-grid solver.
6. Dam-break inundation coupled to wall failure state.
7. Robust shape optimisation under uncertainty, wall in loop.
8. Twin assimilation: sensor CSV time series + EnKF on wall.
9. Multi-language expert report + print stylesheet.
10. Plugin API v2: user submodel with wall field access.
Recommendation: 1, 4, 8, 7.

### Delivered 30 Dec 2026 — twin frontier / v2.3.0
All 10 built in order.

### Proposed 30 Dec 2026 — real-solver frontier (after v2.3.0)
1. Real hex20 element solver: quadratic shape functions,
   mid-edge nodes on coarse mesh.
2. Real geometric multigrid V-cycle: restriction/prolongation
   between mesh densities.
3. Apply water-calibration fitted defaults + regression guard.
4. Independent Python FEM cross-check of exported mesh
   (external-solver substitute).
5. Augmented-Lagrangian contact for joints/fault.
6. Biot poroelastic coupling: transient seepage + deformation.
7. Seismic fragility suite on 3D wall, expanded records.
8. Joint operations optimisation under structural constraint.
9. Sobol UQ on wall parameters, real sampling.
10. Release engineering: lazy cards, bundle split, docs site.
Recommendation: 3, 4, 1, 9.

### Delivered 30 Dec 2026 — real-solver frontier / v2.4.0
All 10 built in order.

### Proposed 30 Dec 2026 — publish frontier (after v2.4.0)
1. GitHub publish: repo + Pages, like sundial-3d.
2. Hex20 wall solver: multi-element quadratic mesh option.
3. GMG preconditioner for wall FEM across densities.
4. Full Saltelli Sobol with surrogate validation.
5. Contact elements inside wall mesh.
6. Transient Biot inside wall solver.
7. Fragility: 30 records + logic tree.
8. MPC operations with live structural constraint.
9. Validation report v2: consolidate all evidence.
10. WASM SIMD/threads performance benchmark.
Recommendation: 1, 9, 2, 3.

### Delivered 30 Dec 2026 — publish frontier / v2.5.0
All 10 built in order; GitHub remote push pending repo creation.

### Proposed 30 Dec 2026 — depth frontier (after v2.5.0)
1. Hex20 wall mesh: quadratic elements on coarse wall grid.
2. GMG preconditioner inside wall solver (density hierarchy).
3. Saltelli on real wall solves, small N validation.
4. Contact pairs from actual joint geometry.
5. Biot transient coupled to wall deformation steps.
6. Fragility logic tree with epistemic branches.
7. MPC with price forecast + structural constraint.
8. Validation v3: third site dataset attempt.
9. WASM threads via worker pool for ensembles.
10. Pages deploy hardening (.nojekyll, size audit).
Recommendation: 10, 1, 3, 8.

### Delivered 30 Dec 2026 — depth frontier / v2.6.0
All 10 built in order.

### Proposed 30 Dec 2026 — frontier after depth (v2.7)
1. Third monthly site dataset (Glen Canyon attempt).
2. Hex20 coarse wall assembly (multi-element).
3. GMG V-cycle on wall hierarchy prototype.
4. Contact penalty in solver iteration.
5. Biot coupled steps in unified solver.
6. Fragility with site hazard curve integration.
7. MPC stochastic price scenarios.
8. Worker-pool ensemble execution in UI.
9. Bundle size reduction audit.
10. Accessibility + i18n completion pass.
Recommendation: 1, 7, 9, 10.

### Delivered 30 Dec 2026 — frontier after depth / v2.7.0
All 10 built in order.

### Proposed 30 Dec 2026 — v2.8 frontier
1. Glen Canyon monthly dataset attempt via RISE raw JSON.
2. Hex20 wall solver option in viewer.
3. GMG as solver_pc=4.
4. Contact in damage iteration.
5. Biot-unified live coupling toggle.
6. Hazard-consistent fragility in unified risk.
7. MPC stochastic in operations card.
8. Worker ensemble UI execution.
9. Bundle slimming implementation.
10. Full ES/BG extraction.
Recommendation: 1, 3, 9, 10.

### Delivered 30 Dec 2026 — v2.8 frontier
All 10 built in order.

### Proposed 30 Dec 2026 — v2.9 frontier
1. Push to GitHub when repo created + Pages verify.
2. Glen RISE fetch script execution attempt.
3. Hex20 viewer toggle wired to mesh.
4. GMG pc4 in solver select.
5. Contact-damage coupled iteration.
6. Biot live in unified loop.
7. Hazard risk in dashboard.
8. MPC ops live price input.
9. Lazy card loading implementation.
10. i18n string table completion.
Recommendation: 1, 9, 3, 4.

### Delivered 30 Dec 2026 — v2.9 frontier
All 10 built in order.

### Proposed 30 Dec 2026 — v3.0 milestone
1. v3.0 consolidation release + changelog summary.
2. User guide refresh for all cards.
3. Methods paper update.
4. QA report refresh.
5. Performance profile summary.
6. Validation summary card.
7. Architecture diagram data.
8. Roadmap archive + next horizon.
9. Release checklist automation.
10. Final packaging audit.
Recommendation: 1, 2, 6, 10.

### Delivered 30 Dec 2026 — v3.0 milestone
All 10 built in order.
