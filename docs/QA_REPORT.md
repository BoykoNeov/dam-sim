# QA Report — v1.0.0
All cards exercised headlessly via verify-wasm (903 checks),
verify-ui (161), smoke-dom (659), cargo test (99 incl. seasonal).
Validation regression guard: 7-plant MAPE < 8% asserted in tests.
Browser/device features (WebGL/WebXR/WebRTC/WebGPU/voice/camera)
require on-device confirmation.

## v3.0 QA (30 Dec 2026)
142 Rust tests, 969 WASM checks, 542 UI checks, 659 DOM
smoke checks, 616 exports, 89-field ABI schema.

## Lab audit (30 Dec 2026)
152 Rust reference tests, 981 WASM checks, 516 UI checks, 1,167 DOM
smoke checks, 588 exports. `scripts/audit-labs.mjs --check` verifies that
typed-in lab outputs are marked on the page.

## Lab clean-up, first batch (31 Dec 2026)
153 Rust reference tests, 976 WASM checks, 516 UI checks, 1,163 DOM
smoke checks, 583 exports. 430 typed-in lab outputs remain marked on the
page, down from 558. The buttons of the changed labs were also pressed in
Chromium without script errors.

## Lab clean-up, second batch: prices, finance, energy (31 Dec 2026)
155 Rust reference tests, 968 WASM checks, 516 UI checks, 1,160 DOM
smoke checks, 575 exports. 360 typed-in lab outputs remain marked on the
page. The changed labs were also run in Chromium without script errors.

## Lab clean-up, third batch: sourced ranges, plant, electrical (31 Dec 2026)
155 Rust reference tests, 962 WASM checks, 516 UI checks, 1,158 DOM
smoke checks, 568 exports. 294 typed-in lab outputs remain marked on the
page. The changed labs were also run in Chromium without script errors.
The FMU was not rebuilt.

## Lab clean-up, last batch: ecology, society, AI and the rest (31 Dec 2026)
155 Rust reference tests, 910 WASM checks, 516 UI checks, 1,143 DOM smoke
checks, 528 exports. No typed-in lab outputs remain; 33 assumptions are named in
the code. The audit finds typed-in numbers, not hand-chosen factors inside
formulas. The changed labs were also run in Chromium without script errors.
The FMU was not rebuilt.

## Evaporation and GitHub checks (31 Dec 2026)
156 Rust reference tests plus 3 others, 912 WASM checks, 516 UI checks, 1,147 DOM
smoke checks, 528 exports. The new sliders, the climate button (with a simulated
Open-Meteo reply) and the validation card were run in Chromium. The FMU was not
rebuilt.

## Real records (31 Dec 2026)
162 Rust reference tests plus 3 others, 927 WASM checks, 516 UI checks, 1,150 DOM
smoke checks, 541 exports. The 13 new labs were pressed in Chromium without script
errors. Both monthly records were fetched again from Reclamation and compared:
Grand Coulee matched, Hoover did not and was replaced.

## Published measurements (31 Dec 2026)
165 Rust reference tests plus 3 others, 935 WASM checks, 516 UI checks, 1,150 DOM
smoke checks, 549 exports. The 8 new labs were pressed in Chromium without script
errors. The soil-moisture formula reproduces the station values published with the data.

## Six more published data sets (31 Dec 2026)
167 Rust reference tests plus 3 others, 941 WASM checks, 516 UI checks, 1,150 DOM
smoke checks, 555 exports. The 6 new labs were pressed in Chromium without script
errors. The drone error and the printed-concrete averages agree with the papers.

## 3D wall model on real dams (31 Dec 2026)
170 Rust reference tests plus 3 others, 952 WASM checks, 516 UI checks, 1,150 DOM
smoke checks, 556 exports. The new button was pressed in Chromium without script
errors; it takes about 10 seconds. The FMU was not rebuilt.
