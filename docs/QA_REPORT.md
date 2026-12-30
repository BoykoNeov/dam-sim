# QA Report — v1.0.0
All cards exercised headlessly via verify-wasm (903 checks),
verify-ui (161), smoke-dom (659), cargo test (99 incl. seasonal).
Validation regression guard: 7-plant MAPE < 8% asserted in tests.
Browser/device features (WebGL/WebXR/WebRTC/WebGPU/voice/camera)
require on-device confirmation.

## v3.0 QA (30 Dec 2026)
142 Rust tests, 969 WASM checks, 542 UI checks, 659 DOM
smoke checks, 616 exports, 89-field ABI schema.
