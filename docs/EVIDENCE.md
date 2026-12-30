# Evidence & execution frontier (v1.4.0)

## Real monthly dataset
Hoover Dam / Lake Mead monthly generation, elevation, storage and
release for 2015-2024 are embedded in
`crates/dam-core/src/evidence.rs` from U.S. Bureau of Reclamation RISE
items 5347 (monthly net generation), 6123 (daily elevation), 6124
(daily storage) and 6125 (daily total release). Daily series were
aggregated to calendar-month means; generation is monthly net GWh.
Retrieval script: `scripts/fetch-hoover-rise.py`. USBR data are
provisional and subject to revision; provenance and item IDs are kept
with the dataset. Holdout calibration fits efficiency and
power-release fraction on the training months only and scores the
remaining months without refitting.

## Joint calibration
Generation alone confounds efficiency with flow. The joint posterior
adds head/elevation, release and storage-balance observations plus
unit-test-style priors, reports posterior correlation and
identifiability, enumerates D-optimal sensor subsets and runs a
posterior predictive check.

## Passport evidence campaign
Every passport entry can emit an evidence pack with checks,
uncertainty propagation and the evidence required for upgrade.
Internal tests alone do not upgrade unvalidated coupled/social
dynamics; grades change only with external out-of-sample evidence.

## Autodiff
Forward-mode dual numbers differentiate a unified-solver twin:
main storage/head/power, coupled RK4 and all 82 promoted submodel
relaxation dynamics, with OFF submodels frozen. Derivatives cover
8 parameters, 12 coupled states, 82 submodel states and 2 controls.
The legacy solver contains hash weather, branches and clamps and is
not itself an autodiff program; the differentiable twin is checked
against finite differences of its own primal.

## Native FMU execution
`crates/dam-fmu` builds a generated FMI 3.0 Co-Simulation FMU.
`scripts/package-fmu.py` packages it; `crates/dam-fmi` imports the
FMU, parses modelDescription.xml, loads the platform library and
drives it with rollback + step-doubling error control. The master
currently imports stored-entry FMU zips and reports deflated
third-party FMUs precisely instead of misreading them.
