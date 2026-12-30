# Transfer & operations frontier (v1.5.0)

- **Multi-site transfer**: Grand Coulee/Roosevelt monthly data
  2015-2024 (USBR RISE, provisional; provenance in data/README.md).
  Hoover-fitted efficiency/fraction applied unchanged; transfer
  penalty vs Coulee's own fit is reported, not tuned away.
- **State-space calibration**: SMC particle filter over efficiency,
  release fraction and evaporation scale with latent inflow from the
  storage balance; ESS, resampling and one-step RMSE reported.
- **Literature evidence**: graded scores vs published ranges for
  ecology/market/structural layers. Candidates only; passport
  grades change with site data fitted out-of-sample.
- **Legacy differentiation**: twin autodiff vs legacy finite
  differences on the identically-defined energy objective.
  Sign agreement/correlation reported; disagreement keeps the
  legacy solver authoritative.
- **Live twin ops**: rolling skill vs persistence and 2-sigma drift
  alarms on the real Hoover series.
- **Colorado cascade**: Glen+Hoover+downstream screening shares on
  the real series; treaty cut is a screening proxy.
- **Spatial live coupling**: adaptive spatial fields interleaved
  with unified months, feedback into coupled state each month.
- **Decision layer**: robust release under posterior spread, sensor
  value-of-information, adaptive trigger from real elevations.
- **Classroom**: rubric scoring anchored to validation values;
  cohort simulated, not real students. Multi-user presence remains
  a UI/transport follow-up, not claimed.
- **Platform**: plugin passport contract + bounded sandbox step,
  offline LWW sync merge with conflict counting. Store-ready native
  builds remain CI artefacts; signing conditional on certificates.
