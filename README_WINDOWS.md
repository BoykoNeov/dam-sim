# Running on Windows

## Just run it (no install)
The simulator is a single self-contained file: `dist\index.html`
(Rust core compiled to WebAssembly, inlined). On Windows:

- Double-click `run-windows.bat`, or
- Double-click `dist\index.html` itself.

It opens in your default browser (Edge, Chrome, Firefox — any
current version; the gzip `DecompressionStream` API is required,
supported in Edge/Chrome 80+ and Firefox 113+). No server, no
internet, no admin rights needed. Everything runs locally.

If Windows SmartScreen or your browser warns about a local file,
choose "Keep" / allow — it is a plain HTML file with no installer
and no network calls required for the core simulation.

## Rebuild from source on Windows
Prerequisites:
1. Rust: install from https://rustup.rs (default options), then
   in a terminal: `rustup target add wasm32-unknown-unknown`
2. Python 3: https://www.python.org/downloads/ — tick
   "Add python.exe to PATH" during install.
3. Optional, for verification scripts: Node.js LTS from
   https://nodejs.org

Build (any one of):
- Double-click `scripts\build-web.bat`
- PowerShell: `powershell -ExecutionPolicy Bypass -File scripts\build-web.ps1`
- Git Bash / WSL: `./scripts/build-web.sh`

Output: `dist\index.html` (single file) and `web\pkg\dam_core.wasm`.

## Test / verify on Windows
```bat
cargo test --release
node scripts\verify-wasm.mjs
node scripts\verify-ui.mjs
node scripts\smoke-dom.mjs
```

## Notes
- Paths with spaces are fine; keep the folder structure intact.
- The multi-file dev version is `web\index.html` + `web\pkg\`;
  browsers block WASM fetch from `file://` in some configs, so
  prefer the single-file `dist\index.html`, or serve `web\` with
  `python -m http.server` and open http://localhost:8000
- Archive extraction: use Windows Explorer "Extract All" or
  7-Zip for `dam-sim.tar.gz`.
