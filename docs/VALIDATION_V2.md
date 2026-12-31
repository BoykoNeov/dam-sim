# Validation Report v2 — 30 December 2026

Consolidated evidence for the dam & hydropower simulator.
Screening model; not design sign-off.

## Energy core
- 7 real plants, eta=0.90, no per-plant tuning: MAPE ~4%.
- Hoover monthly 2015-2024 (USBR RISE, provisional):
  holdout MAPE 1.1%, fitted efficiency 0.85 (0.89 times 0.96 of the release).
  The 8.0% reported before came from a file that was not the Reclamation record.
- Grand Coulee monthly 2015-2024: fitted MAPE 4.4%;
  Hoover-to-Coulee transfer MAPE 7.6%.

## Mechanisms
- Spillway weir implied gate heads pass at 4 plants.
- Reservoir geometry recalibrated V~h^2.6.
- Concrete volume x1.01 of Hoover/Grand Coulee after valley
  factor calibration (broad-valley caveat).
- Evaporation within 13% of measurements at three lakes; sediment benchmarks.

## 3D wall
- Mesh convergence: Richardson extrapolated crown 48.2 mm,
  error estimate 3.4%, grade 2/3.
- Hoover seasonal displacement: fitted range 25.2 mm vs
  published ~25 mm, ratio 1.01 (fitted water amplitude/joint).
- Independent Python hex8 FEM confirms locking magnitude
  (80.0 mm vs exact 133.3); hex20 element 101.9 mm.
- Gravity-wall geometry bug found via Coulee preset and fixed.

## Published figures (31 December 2026)
One simulated year of the default plant, not typed values.

Compared with real figures:
- Hourly spot-price variation 0.55 of the mean, German prices 2019-2026 0.41-0.76:
  inside. The spot model is fitted to the odd years. The even years, left out of
  the fit, average 0.63; their dearest 42% of hours average 1.52 times the mean,
  the model's 1.50. The merit-order market, not fitted, gives 0.50.
- Arch stress of Monticello Dam: 4.8 MPa from our ring formula, 3.9 MPa (566 psi)
  in the Bureau of Reclamation's complete trial-load analysis, 23% too high. This
  is a rough comparison. Our formula gives the arch the whole water load; theirs
  shares it with the cantilevers and adds an earthquake and temperature.
  Source: Design Manual for Concrete Arch Dams, 1977, figures B-2, B-3 and F-11,
  https://www.damtoolbox.org/images/3/3b/Design_of_Arch_Dams.pdf

Compared with limits, which say whether a plant is acceptable, not whether the
model is right:
- Lowest dissolved oxygen 6.9 mg/L. EPA one-day minimum for coldwater fish: 4 for
  grown fish (met), 8 for eggs and young (missed).
  https://www.epa.gov/system/files/documents/2021-07/parameter-factsheet_do.pdf
- Highest stress 3.1 MPa. Reclamation allows a third of the strength, at most
  10.3 MPa (1,500 psi), under usual loads (section 3-18): met.

The earlier ranges, 5-10 mg/L and 3-8 MPa, had no source and are gone. Measured
oxygen below seven real dams (`data/oxygen-below-dams-usgs-2015-2024.csv`) falls
to anywhere from 0 to 10.7 mg/L at its yearly lowest, so it cannot test the
oxygen model without the details of each dam.

Sediment, evaporation and capacity factor (their earlier ranges had no source):
- Evaporation, m a year, model against measured: Lake Mead 1.92 / 1.98 (-3%), Reedy
  Lake 1.51 / 1.51 (0%), Lake Okeechobee 1.60 / 1.84 (-13%). The model gets only the
  yearly mean climate of each lake (`data/lake-evaporation-usgs.csv`). No constant
  was fitted to these lakes, but the 15 m mixed depth is assumed. The previous
  formula knew only temperature and gave 1.34 at Lake Mead.
  Method: McMahon et al. 2013, https://doi.org/10.5194/hess-17-1331-2013
- Storage lost to sediment: the middle 90% of 211 U.S. reservoirs of 10,000
  acre-feet or more lose 0-0.83% a year, median 0.14%
  (`data/reservoir-storage-loss-ressed.csv`). Most surveys predate 1990.
- Capacity factor: the middle 90% of 595 U.S. hydro plants of 10 MW or more average
  0.15-0.68, median 0.38 (`data/hydro-capacity-factor-us-2005-2025.csv`).
The last two ranges are wide, so being inside them is weak evidence.

## Passport
- 158 entries: 12 real-case, 46 benchmarked, 76 plausible,
  24 unvalidated. Internal tests verify implementation,
  not real-world validity.

## Limits
Reduced-order labs, synthetic seismic records, live connectors
untested from sandbox, Windows/Tauri unverified on target,
CalculiX external run not completed in sandbox.
