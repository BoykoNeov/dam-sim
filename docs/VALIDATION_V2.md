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
- 3D wall model on three real arch dams: see "Wall model on real dams" below.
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

## Wall model on real dams (31 December 2026)
Page button "3D wall on real dams"; `wall_check.rs`. Shapes, stiffness, density and
water level are the published ones. Nothing was adjusted to make our model fit, but the
solver was corrected after the first comparison (next list). Sources: `data/README.md`.

Stress, Monticello Dam, weight and water, 31 points at the crown on both faces, against
the contour plots of another program (EADAP), which run from -2.8 to +1.4 MPa:
- Typical difference 0.23 MPa (medium mesh), 0.26 (fine).
- Worst at the foot: downstream compression 3.7 MPa against 2.8, upstream tension
  low on the face 0.5 against 1.0.

Natural frequencies, Hz, fine mesh, model against published:
- With water, measured on the dam. Monticello 3.15 / 3.54 / 4.60 / 5.75 against
  3.12 / 3.55 / 4.70 / 6.00. Xiang Hong Dian 4.09 / 4.45 / 5.37 / 6.49 against
  4.1 / 4.3 / 5.1 / 6.0. Morrow Point 3.19 / 3.37 against 2.95 / 3.30.
- Without water, calculated by others. Monticello 3.81 / 4.14 / 5.26 / 6.46 against
  3.85 / 4.24 / 5.47 / 6.69 (EACD-3D; ADAP gives 3.77 / 4.09 / 5.23 / 6.31). Xiang Hong
  Dian 4.48 / 4.75 / 5.64 / 6.73 against 4.40 / 4.62 / 5.38 / 6.14. Morrow Point
  3.57 / 3.97 against 3.42 / 3.91.
- The stiffness of Monticello and Xiang Hong Dian was fitted by the reports' authors to
  the measured frequencies with their own models, so these two test whether our model
  agrees with theirs. Morrow Point's comes from drilled cores and is the only
  independent one.
- Morrow Point's report explains its low 2.95 Hz by the compressibility of water. Its own
  model without that gives 3.30. Ours has none either, so its higher resonances (3.95,
  5.40 Hz measured) are not compared; the third frequency here is 5.1 Hz.

What the comparison changed:
- Rock: the narrow blocks of the generic wall gave stresses 0.60 MPa off and 46% more
  crest movement. Real dams now stand on rock one dam height wide. **The generic wall
  of the wall card and the labs built on it still have the narrow blocks**: that
  wall ends in high side faces for which the wider rock does not fit.
- Water: Westergaard's formula gave 2.65 Hz for Monticello where 3.12 was measured. All
  walls now carry the mass of an incompressible reservoir (within 1% of the exact
  answer for a straight wall).
- Higher frequencies were up to a third too high for lack of shape vectors (all walls).

Left out: the static crest movement of Xiang Hong Dian, because its report does not
make clear which stiffness the figure uses; Quan Shui, Techi and Flaming Gorge, for
lack of a usable shape or results.

## Passport
- 158 entries: 12 real-case, 46 benchmarked, 76 plausible,
  24 unvalidated. Internal tests verify implementation,
  not real-world validity.

## Limits
Reduced-order labs, synthetic seismic records, live connectors
untested from sandbox, Windows/Tauri unverified on target,
CalculiX external run not completed in sandbox.
