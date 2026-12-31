# Validation Report v2 — 30 December 2026

Consolidated evidence for the dam & hydropower simulator.
Screening model; not design sign-off.

## Energy core
- 7 real plants, eta=0.90, no per-plant tuning: MAPE ~4%.
- Hoover monthly 2015-2024 (USBR RISE, provisional):
  holdout MAPE 8.0%, fitted eta 0.930.
- Grand Coulee monthly 2015-2024: fitted MAPE 4.4%;
  Hoover-to-Coulee transfer MAPE 18.1% (penalty is the finding:
  pumping/net generation).

## Mechanisms
- Spillway weir implied gate heads pass at 4 plants.
- Reservoir geometry recalibrated V~h^2.6.
- Concrete volume x1.01 of Hoover/Grand Coulee after valley
  factor calibration (broad-valley caveat).
- Evaporation 1.6 vs Mead ~2.0 m/yr; sediment benchmarks.

## 3D wall
- Mesh convergence: Richardson extrapolated crown 48.2 mm,
  error estimate 3.4%, grade 2/3.
- Hoover seasonal displacement: fitted range 25.2 mm vs
  published ~25 mm, ratio 1.01 (fitted water amplitude/joint).
- Independent Python hex8 FEM confirms locking magnitude
  (80.0 mm vs exact 133.3); hex20 element 101.9 mm.
- Gravity-wall geometry bug found via Coulee preset and fixed.

## Published ranges (31 December 2026)
One simulated year of the default plant, not typed values:
- lowest dissolved oxygen 6.9 mg/L, published 5-10: inside.
- highest stress 3.1 MPa, published 3-8: inside, at the low end.
- hourly spot-price variation 0.55 of the mean, German prices 2019-2026 0.41-0.76:
  inside. The spot model is fitted to the odd years. The even years, left out of
  the fit, average 0.63; their dearest 42% of hours average 1.52 times the mean,
  the model's 1.50. The merit-order market, not fitted, gives 0.50.
- The oxygen and stress ranges have no source recorded in this repository. The
  earlier price figure of 0.8 had none either, and real data did not support it.

## Passport
- 158 entries: 12 real-case, 46 benchmarked, 76 plausible,
  24 unvalidated. Internal tests verify implementation,
  not real-world validity.

## Limits
Reduced-order labs, synthetic seismic records, live connectors
untested from sandbox, Windows/Tauri unverified on target,
CalculiX external run not completed in sandbox.
