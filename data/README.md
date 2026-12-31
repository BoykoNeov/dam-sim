# Hoover / Lake Mead monthly dataset 2015-2024

Retrieved 30 Dec 2026 from U.S. Bureau of Reclamation RISE
(https://data.usbr.gov/rise/api/result, Accept: application/vnd.api+json):
- item 5347 Hoover Power Plant Monthly Plant Net Generation-kWh
  (values dated the 1st represent that month's total; converted to GWh)
- item 6123 Lake Mead daily elevation, ft (calendar-month mean)
- item 6124 Lake Mead daily storage, acre-feet (calendar-month mean)
- item 6125 Lake Mead daily total release, cfs (calendar-month mean)

120 months, no missing months or days (3,653 daily records per daily
item). USBR disclaimer: "Data are provisional and subject to revision
unless otherwise noted." The low December 2019 (80.5 GWh, 3,576 cfs) is
in the source. Reproduce with scripts/fetch-hoover-rise.py.

**Corrected 31 December 2026.** The file bundled before then named the same
source but did not hold its numbers: only December 2019 generation and release
matched, generation was 33% off on average, and some months gave more energy
than the water held. This file is the script's own output. A test keeps the
copy in `crates/dam-core/src/evidence.rs` identical to it, and another checks
that the months are physically possible.

# Lake Mead capacity

Five levels with their live storage, in `crates/dam-core/src/records.rs`, from
Reclamation's Lake Mead Reservoir Capacity Allocation (2022),
https://www.usbr.gov/lc/region/g4000/LakeMeadReservoirCapacityAllocations_2022.pdf

# Grand Coulee / Roosevelt monthly dataset 2015-2024

Retrieved 30 Dec 2026 from USBR RISE. No daily elevation/release
item exists for this site, so: generation item 5259 (monthly net
kWh -> GWh), elevation item 5253 (monthly END-OF-MONTH forebay ft,
not a daily mean), storage item 134213 (daily acre-feet,
calendar-month mean; 3,644 usable of 3,653 days, incomplete months
2019-11, 2021-11, 2022-11), release derived from items 5262+5256
monthly volumes over calendar seconds. Tailwater reference 957 ft
from item 5254 monthly tailrace (mean 956.9, two low outliers
excluded). Five months have confirmed bad near-zero volume values
in the API (2019-03, 2021-02, 2021-09, 2022-04, 2023-08); they are
kept in the CSV and excluded from transfer scoring. Annual
generation 15.4-21.2 TWh, all years distinct, no duplicate
(generation,elevation) pairs. Provisional data. Reproduce with
scripts/fetch-coulee-rise.py.

# German hourly electricity price statistics 2019-2026

Retrieved 31 Dec 2026 from the German regulator's market data service,
Bundesnetzagentur | SMARD.de, series 4169 (day-ahead price, Germany/Luxembourg,
EUR/MWh), licensed CC BY 4.0. 70,000 hourly prices reduced to one row a year:
mean, variation (standard deviation over mean), negative hours, mean of the
dearest 10% and 42% of hours, and the parts the spot-price model uses. Every
column except `year`, `hours`, `mean_eur_mwh` and `negative_hours` is a fraction
of that year's mean. The model in `crates/dam-core/src/prices.rs` is fitted to
the odd years and tested against the even years. This is one European market;
other markets differ. Reproduce with scripts/fetch-smard-prices.py.

# Oxygen below dams, 2015-2024

Retrieved 31 Dec 2026 from the U.S. Geological Survey daily values service
(https://waterservices.usgs.gov/nwis/dv/, parameter 00300, daily minimum). Public
domain. Yearly lowest daily minimum just below seven dams, only years with at
least 300 days of data (19 site-years). The 0.0 below Table Rock Dam in 2022 is
kept as returned; it may be a sensor fault. Recent values can be provisional.
Reproduce with scripts/fetch-tailwater-oxygen.py.

# U.S. hydro capacity factors, 2005-2025

Retrieved 31 Dec 2026. Megan M. Johnson, 2026, Existing Hydropower Assets (EHA)
Capacity Factor Plant Database, 2005-2025, HydroSource, Oak Ridge National
Laboratory, DOI 10.21951/EHA_CapacityFactor_FY2026/3376399. Mean yearly capacity
factor of the 595 plants of 10 MW or more with at least ten years of data. Pumped
storage is not included. Reproduce with scripts/reduce-us-reservoir-data.py.

# Storage lost to sediment in U.S. reservoirs

Retrieved 31 Dec 2026 from the Reservoir Sedimentation Database (RESSED v1.2),
https://water.usgs.gov/osw/ressed/, provisional U.S. government data. The 211
reservoirs that first held 10,000 acre-feet or more and have two whole-reservoir
surveys at least ten years apart; the rate is the loss between the first and the
last survey as a share of the first. A negative rate means the later survey found
more room, by dredging, raising or measurement error. Most surveys date from 1930
to 1990. Reproduce with scripts/reduce-us-reservoir-data.py (needs mdbtools).

# Lake evaporation, U.S. Geological Survey

Retrieved 31 Dec 2026, public domain. Daily weather over the water and measured
evaporation, reduced to yearly means:
- Lake Mead, March 2010 to February 2012, eddy covariance, Scientific
  Investigations Report 2013-5229, appendix A. The daily values give 1.87 m a year;
  the report's corrected figures, 2.074 and 1.881 m, average 1.98 and are the ones
  compared with. Sunshine is not measured there; 0.85 is the Las Vegas normal (some
  lists give 0.84).
- Reedy Lake 2001-2019, https://doi.org/10.5066/P9F2LHWW, and Lake Okeechobee
  2012-2019, https://doi.org/10.5066/P9UB7N70, Florida, Bowen ratio. Days with a
  missing sensor are left out.
Lake areas and depths in `crates/dam-core/src/evaporation.rs` are approximate.
Reproduce with scripts/reduce-lake-evaporation.py.

# Eight published data sets (31 December 2026)

Retrieved 31 Dec 2026 and reduced by scripts/reduce-published-records.py; the
downloads are not in this repository. Used by `crates/dam-core/src/published.rs`.

- `snake-river-fish-returns.csv`, `columbia-adult-fish-passage.csv`: Columbia River
  DART, Columbia Basin Research, University of Washington, from the PTAGIS tag
  database. Reports https://www.cbr.washington.edu/dart/query/pit_sar_esu (Lower
  Granite to Lower Granite, in-river only and transport only, all rearing types)
  and https://www.cbr.washington.edu/dart/query/pitadult_conrate (Bonneville to
  McNary, fish released above Lower Granite, `trans` = no and only). Young fish of
  2002-2021 and adults of 2002-2024; DART marks later years incomplete or
  provisional. The two routes were not assigned at random.
- `radar-against-gauge-sums.csv`: Lansford, Walsh, Hromadka and Rao, CC0,
  https://doi.org/10.6084/m9.figshare.11811675.v1. 8,830 pairs from ten studies,
  reduced to sums in 20 groups of radar amount, every second pair kept for testing.
  Pairs of one storm can be in both halves; the file does not name storms.
- `wood-jam-backwater.csv`: I. Schalko, ETH Zurich, CC BY 4.0,
  https://doi.org/10.5281/zenodo.2640932. Tests with all values given; volume is
  solid wood over channel width times flow depth squared.
- `lc3-strength-ratios.csv`: D. Benkeser, Georgia Tech,
  https://hdl.handle.net/1853/77036, 20 papers, values read from their figures. The
  database is not openly licensed, so only averages of strength ratios per paper,
  age and clinker group are kept. 18 papers have a plain cement mix to compare with.
- `neutron-soil-moisture-campaigns.csv`: COSMOS-Europe, Bogena et al. 2022, CC BY
  4.0, https://doi.org/10.34731/x9s3-kr48. Stations with two or more days of at
  least 15 soil samples. Samples are weighted by depth and distance after Schroen
  et al. 2017, simplified; the reader reproduces the published station values.
- `people-near-dams.csv`: National Inventory of Dams, U.S. Army Corps of Engineers
  (https://nid.sec.usace.army.mil/, file of 29 Dec 2026), high-hazard dams, and
  those rated poor or unsatisfactory; American Community Survey 2017-2021, tables
  B03002 and C17002, and the 2020 centres of population of 242,335 block groups,
  U.S. Census Bureau. Public domain. Low income is under twice the poverty line.
  Straight-line distance, not flood zones. EPA's EJScreen files, planned first, are
  no longer on EPA's server.
- `roman-dams.csv`: Wikipedia, "List of Roman dams and reservoirs", CC BY-SA 4.0,
  https://en.wikipedia.org/wiki/List_of_Roman_dams_and_reservoirs, mostly after
  Arenillas and Castillo 2003. Dams with height, thickness and length; not checked
  against the books it cites. Sadd el-Kafara:
  https://en.wikipedia.org/wiki/Sadd_el-Kafara.

# Six more published data sets (31 December 2026)

Retrieved 31 Dec 2026 and reduced by scripts/reduce-more-records.py; the downloads
are not in this repository. Used by `crates/dam-core/src/published.rs`.

- `drone-survey-error.csv`: A. Thomsen, Elkhorn Slough,
  https://doi.org/10.6084/m9.figshare.13382063.v1 (gcp.xlsx), described in Haskins et
  al. 2021, https://doi.org/10.3389/fenvs.2021.642906. The file states no licence, so
  only the average error per flight is kept. Flights at 75 m with 0 and 2 markers are
  left out, as in the paper, and with 3 because its heights repeat those with 2.
- `satellite-clear-views.csv`: scene list of Copernicus Sentinel-2 L2A for 2023 and
  2024 from Earth Search, https://earth-search.aws.element84.com/v1 (free and open
  Copernicus data). One grid square per lake; clear means under 20% cloud in the scene.
- `quantum-gravity-days.csv`: Cooke, Champollion and Le Moigne, CC BY 4.0,
  https://doi.org/10.5281/zenodo.4279110 (gravity.zip = AQGB_data.zip). Daily medians of
  AQG#B01 and iGrav#002 with the same tides, pole tide and distant loads removed; each
  corrects air pressure itself. Days need 72 ten-minute values. The authors leave parts
  of early February out.
- `bat-boxes.csv`: Pschonny, Leidinger, Leitl and Weisser 2022, CC0,
  https://doi.org/10.5061/dryad.brv15dvbc (bats.txt = 1_box_occupancy.txt). Counted per
  2 km square, type and age (old: five years or more). FLH14 is the gable box, FGRH the
  colony box, FKBet the flat box.
- `printed-concrete-strength.csv`: RILEM TC 304-ADC, ILS-mech, CC BY 4.0,
  https://doi.org/10.14459/2023mp1705940 (concrete.db, from
  https://zenodo.org/records/12200570). Specimens up to 55 mm wide and over 20 days old,
  three or more per group; "delayed" is the long pause between layers (Dev1).
- `dam-safety-steps.csv`: National Inventory of Dams, as above, high-hazard dams without
  associated structures. In time means the last inspection is no older than the dam's own
  interval plus three months on the date its record was updated.

# Arch dams for testing the wall model (31 December 2026)

Dimensions, material values, frequencies and stresses typed from these reports into
`crates/dam-core/src/sites.rs` and `wall_check.rs`; the reports are not in this repository.
Reports of U.S. agencies and of universities for the National Science Foundation; they
state no licence, so only single figures are used. Retrieved 31 Dec 2026.

- Monticello, shape: Bureau of Reclamation, Design of Arch Dams, 1977, figure C-7,
  https://www.damtoolbox.org/images/3/3b/Design_of_Arch_Dams.pdf
- Monticello, stresses: Y. Ghanaat, EADAP user's manual,
  https://nehrpsearch.nist.gov/static/files/NSF/PB91212522.pdf. Read by eye off the
  contour plots, good to about 0.05 MPa and a few percent of the height.
- Monticello, frequencies: Dynamic reservoir interaction with Monticello Dam,
  UCB/EERC-87/21, https://nehrpsearch.nist.gov/static/files/NSF/PB88179023.pdf
- Morrow Point, shape: Hall and Chopra, UCB/EERC-80/39, table 8.1,
  https://nehrpsearch.nist.gov/static/files/NSF/PB81152324.pdf
- Morrow Point, frequencies without water: Fok and Chopra, UCB/EERC-85/07, table 5.1,
  https://nehrpsearch.nist.gov/static/files/NSF/PB86139672.pdf
- Morrow Point, measured: Duron and Hall, EERL 87-02, table 1,
  https://nehrpsearch.nist.gov/static/files/NSF/PB89194435.pdf
- Xiang Hong Dian: UCB/EERC-84/02, tables 3.4, 4.7 and 4.8,
  https://nehrpsearch.nist.gov/static/files/NSF/PB84209402.pdf. The thickness is read off
  a drawing.
