#!/usr/bin/env python3
"""Build Coulee monthly elevation/storage/release from raw RISE JSON.

Usage: process-coulee-downloads.py elev.json water.json other.json
       storage.json out.csv
Generation column is filled separately from verified item 5259.
"""
import csv
import json
import sys
from collections import defaultdict


def load_monthly(path):
    with open(path) as f:
        payload = json.load(f)
    seen = {}
    conflicts = 0
    for row in payload.get("data", []):
        attrs = row["attributes"]
        if attrs.get("result") is None:
            continue
        month = str(attrs["dateTime"])[:7]
        value = float(attrs["result"])
        if month in seen:
            if seen[month] != value:
                conflicts += 1
            continue
        seen[month] = value
    return seen, conflicts, len(payload.get("data", []))


def days_in_month(year, month):
    if month == 2:
        return 29 if (year % 4 == 0 and year % 100 != 0) \
            or year % 400 == 0 else 28
    return 30 if month in (4, 6, 9, 11) else 31


def main():
    elev_path, water_path, other_path, storage_path, out_path = \
        sys.argv[1:6]
    elev, elev_conf, elev_n = load_monthly(elev_path)
    water, water_conf, water_n = load_monthly(water_path)
    other, other_conf, other_n = load_monthly(other_path)
    with open(storage_path) as f:
        payload = json.load(f)
    daily = defaultdict(list)
    nulls = 0
    for row in payload.get("data", []):
        attrs = row["attributes"]
        if attrs.get("result") is None:
            nulls += 1
            continue
        daily[str(attrs["dateTime"])[:7]].append(float(attrs["result"]))
    storage = {m: sum(v) / len(v) for m, v in daily.items()}
    print(f"records elev={elev_n} water={water_n} other={other_n} "
          f"storage={len(payload.get('data', []))} nulls={nulls}")
    print(f"conflicting duplicates elev={elev_conf} "
          f"water={water_conf} other={other_conf}")
    bad = []
    with open(out_path, "w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["month", "elevation_ft", "storage_af",
                         "release_cfs"])
        for year in range(2015, 2025):
            for month in range(1, 13):
                key = f"{year:04d}-{month:02d}"
                volume = water.get(key, 0.0) + other.get(key, 0.0)
                release = volume * 43560.0 / (
                    days_in_month(year, month) * 86400.0)
                if release < 10000:
                    bad.append((key, round(release, 1),
                                water.get(key), other.get(key)))
                writer.writerow([
                    key, f"{elev.get(key, 0.0):.2f}",
                    f"{storage.get(key, 0.0):.1f}",
                    f"{release:.1f}"])
    print("bad release months:", bad)
    for name, series in [("elev", elev), ("storage", storage)]:
        means = {}
        for year in range(2015, 2025):
            vals = [series[f"{year:04d}-{m:02d}"] for m in range(1, 13)]
            means[year] = round(sum(vals) / 12, 2)
        print(name, "annual means", means)


if __name__ == "__main__":
    main()
