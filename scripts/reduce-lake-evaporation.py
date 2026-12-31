#!/usr/bin/env python3
"""Reduce USGS daily lake weather and evaporation to the yearly means that
crates/dam-core/src/evaporation.rs is tested against. Writes
data/lake-evaporation-usgs.csv. Needs openpyxl.

usage: reduce-lake-evaporation.py FOLDER

Download these three files into FOLDER first:
  20131210_appA.xlsx         https://pubs.usgs.gov/sir/2013/5229/
  ReedyLake_evaporation.csv  https://doi.org/10.5066/P9F2LHWW
  Lake O Data_1.csv          https://doi.org/10.5066/P9UB7N70"""
import csv, math, sys
from datetime import datetime
from pathlib import Path

import openpyxl

OUT = Path(__file__).resolve().parent.parent / "data/lake-evaporation-usgs.csv"
FOLDER = Path(sys.argv[1])


def saturation(t):  # kPa, FAO-56 equation 11
    return 0.6108 * math.exp(17.27 * t / (t + 237.3))


def sun_above_air(lat, day):  # W/m2, FAO-56 equation 21; day 1..365
    lat, a = math.radians(lat), 2 * math.pi * day / 365
    decl = 0.409 * math.sin(a - 1.39)
    sunset = math.acos(-math.tan(lat) * math.tan(decl))
    return 1367 / math.pi * (1 + 0.033 * math.cos(a)) * (
        sunset * math.sin(lat) * math.sin(decl) + math.cos(lat) * math.cos(decl) * math.sin(sunset))


def reduce(name, days, height_m):
    """days: (month, air C, water C, vapour kPa, wind m/s, evaporation mm). Means of the
    twelve calendar months, so that gaps in one season do not tilt the year."""
    months = [[d for d in days if d[0] == m] for m in range(1, 13)]
    mean = [[sum(d[k] for d in m) / len(m) for k in range(1, 6)] for m in months]
    year = [sum(m[k] for m in mean) / 12 for k in range(5)]
    humidity = sum(m[2] / saturation(m[0]) for m in mean) / 12
    # Logarithmic wind profile over water, roughness 0.2 mm.
    wind = year[3] * math.log(10 / 0.0002) / math.log(height_m / 0.0002)
    return [name, len(days), round(year[0], 1), round(year[1], 1), round(humidity, 2),
            round(wind, 1), round(year[4] * 0.365, 2)]


book = openpyxl.load_workbook(FOLDER / "20131210_appA.xlsx", read_only=True, data_only=True)
mead = [(r[0].month, r[9], r[8], r[12], r[15], r[2])
        for r in book["daily_data"].iter_rows(values_only=True) if isinstance(r[0], datetime)]
# The report corrects the raw 2-year sum to 2.074 and 1.881 m a year.
rows = [reduce("Lake Mead, NV/AZ", mead, 2.9) + [0.85, "Las Vegas normal"]]


def florida(name, file, height_m, lat, c):
    text = (FOLDER / file).read_text(encoding="utf-8-sig")
    days, sun = [], []
    for r in csv.reader(text.splitlines()):
        try:
            date = datetime.strptime(r[0], "%m/%d/%Y")
            v = {k: float(r[i]) for k, i in c.items()}
        except ValueError:
            continue  # header, or a day with a missing sensor
        vapour = (saturation(v["min"]) * v["rhmax"] + saturation(v["max"]) * v["rhmin"]) / 200
        days.append((date.month, v["air"], v["water"], vapour, v["wind"], v["evap"]))
        sun.append((v["sun"], sun_above_air(lat, min(date.timetuple().tm_yday, 365))))
    # FAO-56 equation 35 turned round.
    share = (sum(s for s, _ in sun) / sum(a for _, a in sun) - 0.25) / 0.5
    rows.append(reduce(name, days, height_m) + [round(share, 2), "measured solar radiation"])


florida("Reedy Lake, FL", "ReedyLake_evaporation.csv", 1.8, 28.4,
        dict(sun=3, air=4, min=5, max=6, rhmin=7, rhmax=8, water=9, wind=2, evap=10))
florida("Lake Okeechobee, FL", "Lake O Data_1.csv", 5.9, 26.9,
        dict(sun=1, air=6, min=7, max=8, rhmin=9, rhmax=10, water=11, wind=12, evap=13))

with open(OUT, "w", newline="") as f:
    w = csv.writer(f, lineterminator="\n")
    w.writerow(["lake", "days", "air_c", "water_c", "relative_humidity", "wind_10m_m_s",
                "evaporation_m_year", "sunshine_fraction", "sunshine_source"])
    w.writerows(rows)
print(OUT.read_text())
