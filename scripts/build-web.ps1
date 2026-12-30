# Build the Rust core to WebAssembly and bundle a single-file web view (Windows).
# Requires: Rust (rustup) with wasm32-unknown-unknown target, Python 3.
# Usage:  powershell -ExecutionPolicy Bypass -File scripts\build-web.ps1
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
    if (Test-Path $cargoBin) { $env:PATH = "$cargoBin;$env:PATH" }
}
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "cargo not found. Install Rust from https://rustup.rs then run: rustup target add wasm32-unknown-unknown"
}
$python = $null
foreach ($cmd in @("python", "python3", "py")) {
    if (Get-Command $cmd -ErrorAction SilentlyContinue) { $python = $cmd; break }
}
if (-not $python) { Write-Error "Python 3 not found. Install from https://www.python.org/downloads/ (tick 'Add python.exe to PATH')." }

$env:RUSTFLAGS = "-C strip=symbols"
cargo build --release --target wasm32-unknown-unknown -p dam-core
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
New-Item -ItemType Directory -Force web\pkg, dist | Out-Null
Copy-Item target\wasm32-unknown-unknown\release\dam_core.wasm web\pkg\dam_core.wasm -Force
& $python scripts\bundle.py
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Host "Built web\pkg\dam_core.wasm and dist\index.html (single file, wasm inlined)"
