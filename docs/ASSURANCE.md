# Assurance case and formal checks

Claims are scored separately rather than collapsed into one badge:
energy-core validation, passport coverage, benchmarked-or-better
coverage, dimensional safety, invariant preservation, fuzz pass rate,
selected-mutant detection and disclosed unvalidated fraction.

The assurance run:
- fuzzes plant parameters, state, coupled variables and submodel masks;
- checks finite/non-negative power, bounded health, non-negative
  storage, finite coupled/submodel state and mass-balance error;
- verifies all 82 submodels freeze exactly when toggled off;
- tests eight selected formula mutants against independent references;
- records a deterministic reproducibility hash.

This is not a proof of correctness and not a dam-safety certification.
It is an auditable evidence bundle for the simulator's own claims.
The browser export adds SHA-256 and, where WebCrypto allows, an ECDSA
signature from an ephemeral browser key. That proves bundle integrity
after export, not organisational identity.

CI: `.github/workflows/quality.yml` runs Rust tests, WASM build,
headless verification, schema regeneration checks, a comparison of the
committed page with a fresh build, and Chromium, Firefox and WebKit.
