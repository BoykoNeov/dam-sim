# Credibility passport, calibration and assimilation

## Passport
The registry covers 158 entries: 64 main outputs, 12 coupled variables
and 82 promoted submodels. Each entry states its equation or state
equation, unit, assumptions, evidence source, validation grade,
uncertainty and dependencies.

Grades are deliberately not averaged into a single score:
- **real-case validated** — compared with named real plants/data;
- **benchmarked** — checked against published ranges/patterns or analytic references;
- **plausible** — mechanism and magnitude are reasonable, coefficients are reduced-order;
- **unvalidated** — exploratory dynamics without empirical calibration.

The energy core is real-case validated. Coupled, institutional and
social layers remain largely unvalidated. That disclosure is part of
the model output, not a footnote to hide.

## Dimensional safety
`crates/dam-core/src/credibility.rs` defines typed quantities
(`HeadMetres`, `LevelMetres`, `CubicMetresPerSecond`, `Megawatts`,
`MegawattHours`, `MillionCubicMetres`, `UsdPerMwh`, `Usd`) and a
dimension-exponent algebra. Head and level have the same dimension but
different types, so they cannot be swapped accidentally in typed code.
`scripts/gen-layout.py` parses `// ABI:` annotations in `wasm.rs` and
generates `sdk/abi-schema.json`, `sdk/abi-schema.js` and layout
constants. The schema currently has 40 fields.

## Bayesian calibration
Monthly generation is fitted over a grid posterior for efficiency
scale, inflow scale and seasonality scale. An annual Fourier model
discrepancy term is ridge-shrunk so it cannot absorb every parameter
effect. Outputs include posterior means/standard deviations,
eta/inflow correlation, identifiability, residual bias/RMSE/lag-1 and
12-month posterior predictive mean/p10/p90.

The built-in demo series is synthetic, generated from known parameters
(eta scale 0.97, inflow scale 1.08, seasonality scale 1.15) so recovery
can be tested. It is not real plant data. Import a monthly TWh CSV for
site calibration.

## Data assimilation
A 72-member ensemble Kalman filter updates the 12 coupled variables
and eight observation-relevant submodels from level, inflow ratio,
price ratio, dissolved oxygen, damage and reliability observations.
Observation error is inflated for low quality and stale data; gross
outliers are rejected. The posterior is shown before it is applied to
the live unified state.
