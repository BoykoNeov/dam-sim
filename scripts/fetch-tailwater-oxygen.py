#!/usr/bin/env python3
"""Yearly lowest dissolved oxygen just below real dams, from USGS daily values.

Writes data/oxygen-below-dams-usgs-2015-2024.csv: one row per site and year with
at least 300 days of data. USGS data are in the public domain."""
import csv, urllib.request
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

SITES = {
    "02168504": "Saluda River below Lake Murray Dam, SC",
    "02334430": "Chattahoochee River at Buford Dam, GA",
    "07053450": "White River below Table Rock Dam, MO",
    "09510000": "Verde River below Bartlett Dam, AZ",
    "14149011": "MF Willamette River below Lookout Point Dam, OR",
    "14158850": "McKenzie River below Trail Bridge Dam, OR",
    "14186200": "Middle Santiam River below Green Peter Dam, OR",
}
OUT = Path(__file__).resolve().parent.parent / "data/oxygen-below-dams-usgs-2015-2024.csv"


def rows(site):
    url = ("https://waterservices.usgs.gov/nwis/dv/?format=rdb&parameterCd=00300&statCd=00002"
           f"&startDT=2015-01-01&endDT=2024-12-31&sites={site}")
    with urllib.request.urlopen(url, timeout=60) as r:
        lines = [l.split("\t") for l in r.read().decode().splitlines() if l and l[0] != "#"]
    if not lines:
        return []
    columns = [i for i, h in enumerate(lines[0]) if h.endswith("_00300_00002")]
    years = defaultdict(list)
    for line in lines[2:]:
        values = []
        for i in columns:
            try:
                values.append(float(line[i]))
            except (ValueError, IndexError):
                pass  # gap, ice or equipment code
        if values:
            years[line[2][:4]].append(min(values))
    return [(site, SITES[site], y, len(v), min(v)) for y, v in sorted(years.items()) if len(v) >= 300]


if __name__ == "__main__":
    with ThreadPoolExecutor(4) as pool:
        table = [row for part in pool.map(rows, SITES) for row in part]
    with OUT.open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["usgs_site", "name", "year", "days", "lowest_daily_minimum_mg_l"])
        w.writerows(table)
    print(len(table), "site-years, lowest", min(r[4] for r in table), "highest", max(r[4] for r in table))
