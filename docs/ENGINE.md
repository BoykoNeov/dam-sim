# Engine extraction notes
Reusable patterns: stateless Rust core, raw f64 buffer ABI,
fidelity tiers, operator-splitting unified solver, toggleable
submodel mask (u128), validation regression guard, single-file
gzip-WASM bundle, headless verify scripts. A second simulator
(e.g. wind farm, water network) can reuse all of these.
