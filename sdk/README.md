# SDK
dam-sdk.js wraps the WASM core for headless use (Node/browser).
Python binding: load web/pkg/dam_core.wasm via wasmtime and call
the same exports (dam_validation, dam_post_validation, ...).

Credibility frontier: `passport(index)`, `dimensionalSafety()`,
`assurance(cases, seed)` and generic `call(exportName, inputs)`.
ABI schema: `abi-schema.json` / `abi-schema.js`, generated from Rust
annotations by `scripts/gen-layout.py`. Examples for Python
(wasmtime), R (reticulate) and Julia are in `sdk/examples/`.

Evidence frontier: `realDataset(trainMonths)`,
`jointCalibration(sensorMask, priorStrength)`,
`autodiff(objective, months)` and `gradientOptimise(months)`.
Native FMI: build `crates/dam-fmu`, package with
`scripts/package-fmu.py`, execute with `crates/dam-fmi`
(`dam-fmi dist/DamReservoir.fmu 12`).

Transfer frontier: `siteTransfer()`, `stateSpace(particles)`,
`liveTwinOps()`, `decisionLayer()`.
