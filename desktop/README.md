# Native desktop wrapper (Tauri)
Scaffold for Windows/macOS/Linux installers around the same
single-file web build. Build on the target OS:
  cargo install tauri-cli --version "^2"
  cd desktop && cargo tauri build
Requires platform webview (WebView2 on Windows, usually present).
The frontend is ../dist/index.html via tauri.conf.json frontendDist.
Not built in the Linux sandbox (no Windows/macOS toolchain there);
scaffold is complete and standard Tauri v2 layout.
