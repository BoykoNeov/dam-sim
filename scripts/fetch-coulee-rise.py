#!/usr/bin/env python3
"""Fetch Grand Coulee / Roosevelt RISE series and emit monthly CSV.

No daily elevation/release item exists for this site in RISE, so:
- 5259 monthly net generation kWh -> GWh
- 5253 monthly end-of-month forebay elevation ft (not a daily mean)
- 134213 daily storage acre-feet -> calendar-month mean
- release derived from 5262 (water for generation) + 5256 (other
  water released) acre-feet over calendar seconds
- 5254 monthly end-of-month tailrace elevation (reference only)
USBR data are provisional and subject to revision.
"""
import csv
import json
import sys
import urllib.parse
import urllib.request
from collections import defaultdict

BASE = "https://data.usbr.gov/rise/api/result"
ITEMS = {
    "generation_kwh": 5259,
    "elevation_ft": 5253,
    "storage_af": 134213,
    "water_generation_af": 5262,
    "other_released_af": 5256,
    "tailrace_ft": 5254,
}
START = "2015-01-01"
END = "2025-01-01"


def fetch(item_id):
    rows = []
    page = 1
    while True:
        query = urllib.parse.urlencode({
            "itemId": item_id,
            "itemsPerPage": 10000,
            "page": page,
            "dateTime[after]": START,
            "dateTime[before]": END,
            "order[dateTime]": "asc",
            "format": "jsonapi",
        })
        request = urllib.request.Request(
            f"{BASE}?{query}",
            headers={"accept": "application/vnd.api+json"})
        with urllib.request.urlopen(request, timeout=60) as response:
            payload = json.load(response)
        rows.extend(row["attributes"] for row in payload.get("data", []))
        meta = payload.get("meta", {})
        if page >= int(meta.get("lastPage", page)):
            return rows
        page += 1


def days_in_month(year, month):
    if month == 2:
        return 29 if (year % 4 == 0 and year % 100 != 0) \
            or year % 400 == 0 else 28
    return 30 if month in (4, 6, 9, 11) else 31


def main():
    monthly = defaultdict(dict)
    daily_storage = defaultdict(list)
    for name, item_id in ITEMS.items():
        seen = {}
        for row in fetch(item_id):
            if row.get("result") is None:
                continue
            date = str(row["dateTime"])[:10]
            month = date[:7]
            value = float(row["result"])
            if name == "storage_af":
                daily_storage[month].append(value)
                continue
            # De-duplicate monthly duplicates, keep first per month.
            if month in seen:
                continue
            seen[month] = value
            monthly[month][name] = value
    for month, values in daily_storage.items():
        monthly[month]["storage_af"] = sum(values) / len(values)
    writer = csv.writer(sys.stdout)
    writer.writerow(["month", "generation_gwh", "elevation_ft",
                     "storage_af", "release_cfs"])
    annual = defaultdict(float)
    for year in range(2015, 2025):
        for month in range(1, 13):
            key = f"{year:04d}-{month:02d}"
            row = monthly.get(key, {})
            generation = row.get("generation_kwh", 0.0) / 1.0e6
            annual[year] += generation
            volume_af = row.get("water_generation_af", 0.0) \
                + row.get("other_released_af", 0.0)
            release = volume_af * 43560.0 \
                / (days_in_month(year, month) * 86400.0)
            writer.writerow([
                key, f"{generation:.3f}",
                row.get("elevation_ft", ""),
                row.get("storage_af", ""),
                f"{release:.1f}",
            ])
    print("# annual generation GWh:", dict(annual), file=sys.stderr)


if __name__ == "__main__":
    main()
