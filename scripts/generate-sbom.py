#!/usr/bin/env python3
"""Generate a small SPDX 2.3 JSON SBOM for the release bundle."""
import hashlib
import json
import pathlib
import sys

root = pathlib.Path(__file__).resolve().parent.parent
output = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else root / "dist/sbom.spdx.json"
files = [
    "dist/index.html", "Cargo.toml", "Cargo.lock",
    "crates/dam-core/Cargo.toml", "crates/dam-fmi/Cargo.toml",
    "crates/dam-fmu/Cargo.toml", "sdk/abi-schema.json",
]
packages = []
for rel in files:
    path = root / rel
    if not path.exists():
        continue
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    packages.append({
        "name": rel,
        "SPDXID": "SPDXRef-" + rel.replace("/", "-").replace(".", "-"),
        "versionInfo": "1.4.0",
        "downloadLocation": "NOASSERTION",
        "filesAnalyzed": False,
        "checksums": [{"algorithm": "SHA256", "checksumValue": digest}],
    })
sbom = {
    "spdxVersion": "SPDX-2.3",
    "dataLicense": "CC0-1.0",
    "SPDXID": "SPDXRef-DOCUMENT",
    "name": "dam-sim-1.4.0",
    "documentNamespace": "https://example.invalid/dam-sim/sbom/1.4.0",
    "creationInfo": {
        "created": "2026-12-30T00:00:00Z",
        "creators": ["Tool: dam-sim generate-sbom.py"],
    },
    "packages": packages,
    "hasExtractedLicensingInfos": [],
}
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text(json.dumps(sbom, indent=2) + "\n")
print(f"SBOM: {output} ({len(packages)} packages/files)")
