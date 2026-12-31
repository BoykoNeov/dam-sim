#!/usr/bin/env python3
"""Fetch Hoover/Lake Mead RISE series and emit monthly CSV.

Items: 5347 monthly net generation kWh, 6123 daily elevation ft,
6124 daily storage acre-feet, 6125 daily total release cfs.
Daily items are aggregated to calendar-month means.
"""
import calendar
import csv
import json
import sys
import urllib.parse
import urllib.request
from collections import defaultdict

BASE = "https://data.usbr.gov/rise/api/result"
ITEMS = {
    "generation_kwh": 5347,
    "elevation_ft": 6123,
    "storage_af": 6124,
    "release_cfs": 6125,
}
START = "2015-01-01"
END = "2025-01-01"  # before is exclusive at 07:00 UTC stamps; keeps 2024-12-31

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
        })
        request = urllib.request.Request(
            f"{BASE}?{query}",
            headers={"accept": "application/vnd.api+json"})
        with urllib.request.urlopen(request, timeout=60) as response:
            payload = json.load(response)
        data = payload.get("data", [])
        rows.extend(row["attributes"] for row in data)
        meta = payload.get("meta", {})
        if page >= int(meta.get("lastPage", page)):
            return rows
        page += 1

def main():
    monthly = defaultdict(dict)
    daily = defaultdict(lambda: defaultdict(list))
    for name, item_id in ITEMS.items():
        for row in fetch(item_id):
            date = str(row["dateTime"])[:10]
            month = date[:7]
            value = float(row["result"])
            if name == "generation_kwh":
                monthly[month]["generation_gwh"] = value / 1.0e6
            else:
                daily[month][name].append(value)
    for month, series in daily.items():
        for name, values in series.items():
            monthly[month][name] = sum(values) / len(values)
    writer = csv.writer(sys.stdout)
    writer.writerow(["month", "generation_gwh", "elevation_ft",
                     "storage_af", "release_cfs"])
    for year in range(2015, 2025):
        for month in range(1, 13):
            key = f"{year:04d}-{month:02d}"
            row = monthly.get(key, {})
            writer.writerow([key] + [
                format(row[name], f".{digits}f") if name in row else ""
                for name, digits in (("generation_gwh", 3), ("elevation_ft", 2),
                                     ("storage_af", 0), ("release_cfs", 1))])

if __name__ == "__main__":
    main()
