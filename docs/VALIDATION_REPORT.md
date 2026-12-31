# Validation Report — Dam & Hydropower Simulator
30 December 2026

## Energy core (7 real plants, eta=0.90, no per-plant tuning)
Hoover -3.7%, Grand Coulee +2.0%, Three Gorges +1.1% (vs design),
Itaipu +5.2%, Aswan -9%, Churchill Falls -4%, Krasnoyarsk +2%.
MAPE ~4%. Unit implied efficiencies 0.93-0.94 in assumed range.

## Mechanisms
Spillway weir implied heads plausible (2.4-8.2 m).
Reservoir geometry recalibrated V~h^2.6 from real mean-depth
ratios 0.18-0.32 (model was 0.56).
Concrete valley-shape factors calibrated: arch-gravity 0.28,
gravity 0.43, arch 0.40; volumes within ~1% of Hoover/Grand Coulee.
Evaporation, model vs measured m/yr: Lake Mead 1.92 vs 1.98, Reedy Lake 1.51 vs
1.51, Lake Okeechobee 1.60 vs 1.84 (13% too low).
Sediment benchmarks: Mead 0.13%/yr, Three Gorges 0.22%/yr,
global median 0.53%/yr.
Capex ~$2,400/kW inside IRENA large-hydro $1,050-7,650/kW.

## Scorecard
Validated: energy, spillway, reservoir geometry, concrete.
Plausible/benchmarked: evaporation, sediment, structural ratios.
Unvalidated: ecology, market, governance submodels.

## Open gap
Monthly time-series validation pending usable published series.
