#!/usr/bin/env python3
"""Reduce two U.S. datasets to the ranges the evidence scores use.

1. Capacity factors 2005-2025, Oak Ridge National Laboratory (EHA). Downloaded.
   Writes data/hydro-capacity-factor-us-2005-2025.csv: one row per plant of 10 MW
   or more with at least ten years of data.
2. Reservoir surveys, USGS RESSED v1.2 (2009). Downloaded; needs mdb-export from
   mdbtools. Writes data/reservoir-storage-loss-ressed.csv: one row per reservoir
   of 10,000 acre-feet or more surveyed at least ten years apart."""
import csv, io, subprocess, tempfile, urllib.request
from collections import defaultdict
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "data"
CAPACITY = ("https://hydrosource.s3.us-east-2.amazonaws.com/files/data/datasets/"
            "eha-capacity-factor-plant-database-2005-2025/EHA_Annual_CapacityFactor.csv")
SURVEYS = "https://water.usgs.gov/osw/ressed/db_doc/RESSED_v1.2.mdb"


def get(url):
    with urllib.request.urlopen(url, timeout=120) as r:
        return r.read()


def write(name, header, rows, column):
    with open(DATA / name, "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(header)
        w.writerows(rows)
    v = sorted(r[column] for r in rows)
    q = [v[int(k * (len(v) - 1))] for k in (0.05, 0.5, 0.95)]
    print(f"{name}: {len(rows)} rows, 5% / median / 95% = {q}")


plants = defaultdict(list)
for r in csv.DictReader(io.StringIO(get(CAPACITY).decode("cp1252"))):
    try:
        plants[r["EHA_PtID"]].append((r["EHA_PlantName"], r["State"], float(r["Capacity_MW"]),
                                      float(r["Capacity_Factor"].strip("%")) / 100))
    except ValueError:
        pass
rows = [(y[-1][0].strip(), y[-1][1], y[-1][2], len(y), round(sum(v[3] for v in y) / len(y), 3))
        for y in plants.values() if len(y) >= 10 and y[-1][2] >= 10]
write("hydro-capacity-factor-us-2005-2025.csv",
      ["plant", "state", "capacity_mw", "years", "mean_capacity_factor"], sorted(rows), 4)

with tempfile.TemporaryDirectory() as d:
    mdb = Path(d) / "ressed.mdb"
    mdb.write_bytes(get(SURVEYS))
    table = lambda t: csv.DictReader(io.StringIO(
        subprocess.run(["mdb-export", mdb, t], capture_output=True, text=True, check=True).stdout))
    names = {r["dsnum"]: (r["res_name"], r["state_fips_alpha_3"]) for r in table("RSED01")}
    surveys = defaultdict(dict)
    for r in table("RSED04"):
        # Whole reservoir only, not one of its storage pools.
        if r["pool_id"] in ("T", "") and r["yrsurv_decimal"] and r["capacity"]:
            year, capacity = float(r["yrsurv_decimal"]), float(r["capacity"])
            if year > 1700 and capacity > 0:
                surveys[r["dsnum"]][year] = capacity
rows = []
for k, s in surveys.items():
    first, last = min(s), max(s)
    if last - first >= 10 and s[first] >= 10_000:
        rows.append((*names.get(k, ("", "")), int(first), int(last), round(s[first]), round(s[last]),
                     round((s[first] - s[last]) / s[first] / (last - first) * 100, 3)))
write("reservoir-storage-loss-ressed.csv",
      ["reservoir", "state", "first_survey", "last_survey", "first_acre_feet", "last_acre_feet",
       "loss_percent_per_year"], sorted(rows), 6)
