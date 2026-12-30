# Methods (draft)
Reduced-order coupled dam/hydropower simulator: Rust core to
WebAssembly, 8 subsystems x 4 fidelity tiers, unified solver
with 72 toggleable submodels, operator splitting. Validation
against 7 real plants (MAPE ~4% annual energy), mechanism
checks (spillway, geometry, concrete, evaporation, sediment,
cost) with two recalibrations documented. Limitations:
reduced-order labs, unvalidated ecology/market/governance.

## v3.0 methods addendum
Hex20 serendipity element, geometric multigrid V-cycle,
Saltelli Sobol, augmented-Lagrangian contact, Biot coupling,
fragility logic tree, MPC operations. Screening models;
validation summary in docs/VALIDATION_V2.md.
