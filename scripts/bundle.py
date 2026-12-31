#!/usr/bin/env python3
"""Bundle web/ + the .wasm into one self-contained dist/index.html.

The wasm is gzip-compressed then inlined as base64
(window.__WASM_GZIP_BASE64) and decompressed in the browser with
DecompressionStream; app.js otherwise fetches pkg/dam_core.wasm, so the
dev version in web/ and the single-file version run identical code.
"""
import base64
import gzip
import pathlib

root = pathlib.Path(__file__).resolve().parent.parent
html = (root / "web/index.html").read_text()
css = (root / "web/style.css").read_text()
js = (root / "web/app.js").read_text()
wasm_gz = gzip.compress((root / "web/pkg/dam_core.wasm").read_bytes(), compresslevel=9, mtime=0)
wasm_b64 = base64.b64encode(wasm_gz).decode()

html = html.replace(
    '<link rel="stylesheet" href="style.css">',
    f"<style>\n{css}\n</style>",
)
html = html.replace(
    '<script src="app.js"></script>',
    f'<script>window.__WASM_GZIP_BASE64="{wasm_b64}";</script>\n<script>\n{js}\n</script>',
)
out = root / "dist/index.html"
out.parent.mkdir(exist_ok=True)
out.write_text(html)
print(f"dist/index.html: {out.stat().st_size/1024:.0f} KiB")
