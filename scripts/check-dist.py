#!/usr/bin/env python3
"""Compare the just-built dist/index.html with the committed one.

The core is compared unpacked, because the gzip bytes depend on the Python that
packed them. Run after scripts/build-web.sh; exits 1 if the committed file is stale."""
import base64, gzip, hashlib, pathlib, re, subprocess, sys

root = pathlib.Path(__file__).resolve().parent.parent
PACKED = re.compile(r'__WASM_GZIP_BASE64="([^"]+)"')


def parts(html):
    core = gzip.decompress(base64.b64decode(PACKED.search(html).group(1)))
    return {"page": hashlib.sha256(PACKED.sub("", html).encode()).hexdigest(),
            "core": hashlib.sha256(core).hexdigest()}


built = parts((root / "dist/index.html").read_text())
committed = parts(subprocess.run(["git", "show", "HEAD:dist/index.html"], cwd=root,
                                 capture_output=True, check=True).stdout.decode())
stale = [k for k in built if built[k] != committed[k]]
print("dist/index.html is up to date" if not stale else
      f"dist/index.html is stale ({', '.join(stale)}): run scripts/build-web.sh and commit it")
sys.exit(bool(stale))
