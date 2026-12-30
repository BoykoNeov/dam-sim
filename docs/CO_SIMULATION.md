# Sensitivities, stress testing and co-simulation

## Differentiable solver — precise meaning
The 12-variable coupled subsystem is linearised, so its adjoint is
integrated exactly for that subsystem. The full unified solver is not
an autodiff program. Sensitivities for parameters, coupled initial
state, all 82 submodel initial states and all 82 toggle-off effects are
therefore scaled one-sided differences of the real unified solver
(185 evaluations). The UI and code label them accordingly.

## Reverse stress testing
Nine hundred sparse compound-stress directions (drought, flood,
damage, outage, price collapse) are scaled by bisection to the first
breach of safety, flood/freeboard, ecology, licence or finance
margins. The smallest-severity breach is locally refined and then
verified for 12 months in the unified solver. The plausibility /
return-period number is a severity proxy, not a fitted frequency model.

## Adaptive multiresolution
A 2D reservoir diffusion grid, 1D river diffusion-wave line,
groundwater line and grid swing equation exchange fluxes. Coarse/fine
disagreement estimates error; tiers are promoted under a compute
budget by error reduction per cost and demoted if the budget is too
small. This is a co-simulation analysis, not a replacement for the
main unified timestep.

## External co-simulation
External catchment/market models supply 24 monthly inflow and price
multipliers by JSON/CSV. The unified solver advances month by month
with those exchanges. `modelDescription.xml` export follows the FMI
3.0 structure for the exposed variables. The browser does not execute
arbitrary native FMU binaries; use the SDK examples or JSON/CSV
exchange for external models.

Replay capsules contain external series, coupled/submodel state,
toggles, seed, expected Rust replay hash and a SHA-256 of the capsule.
Import verifies the hash and reruns the exchange; a replay-hash
mismatch usually means plant parameters/state differ from export time.

## Portfolio twin
Six named-asset archetypes share budget and crew. Allocation is greedy
by robust marginal benefit under expected and adverse climate/market
scenarios, with health recovery, regret versus equal split and
adaptive-pathway triggers. Asset parameters are screening values, not
audited plant accounts.
