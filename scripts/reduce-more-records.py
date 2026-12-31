#!/usr/bin/env python3
"""Reduce six more published data sets to the small tables in data/.

Usage: python3 -I scripts/reduce-more-records.py <download folder> [step ...]
       python3 -I scripts/reduce-more-records.py <download folder> fetch

"fetch" downloads the satellite scene list to s2.json. The other files (addresses
in data/README.md) must be in the folder:
  gcp.xlsx  gravity.zip  bats.txt  concrete.db  nid.csv  s2.json
Needs openpyxl.
"""
import collections
import concurrent.futures
import csv
import datetime
import io
import json
import math
import pathlib
import re
import sqlite3
import statistics
import sys
import urllib.request
import zipfile

import openpyxl

SOURCE = pathlib.Path(sys.argv[1])
DATA = pathlib.Path(__file__).resolve().parent.parent / "data"

# Reservoir points: latitude, longitude.
LAKES = {
    "Hoover": (36.05, -114.72), "Grand Coulee": (47.97, -118.95), "Oroville": (39.55, -121.45),
    "Three Gorges": (30.85, 110.98), "Itaipu": (-25.35, -54.55), "Aswan High": (23.93, 32.87),
    "Kariba": (-16.55, 28.80), "Akosombo": (6.33, 0.07), "Ataturk": (37.50, 38.35),
    "Mangla": (33.18, 73.68), "Bhakra": (31.42, 76.45), "Sardar Sarovar": (21.83, 73.78),
    "Guri": (7.72, -63.00), "Tucurui": (-3.87, -49.68), "Almendra": (41.25, -6.30),
    "Grande Dixence": (46.07, 7.40), "Bratsk": (56.25, 101.80), "W.A.C. Bennett": (56.03, -122.25),
    "Warragamba": (-33.91, 150.57), "Batang Ai": (1.17, 111.90)}


def write(name, header, rows):
    with open(DATA / name, "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(header)
        w.writerows(rows)
    print(name, len(rows), "rows")


def scenes(lake):
    """Sentinel-2 scenes of 2023 and 2024 that contain the point."""
    lat, lon = LAKES[lake]
    url = "https://earth-search.aws.element84.com/v1/search"
    body = {"collections": ["sentinel-2-l2a"], "intersects": {"type": "Point", "coordinates": [lon, lat]},
            "datetime": "2023-01-01T00:00:00Z/2024-12-31T23:59:59Z", "limit": 250,
            "fields": {"include": ["properties.eo:cloud_cover", "properties.datetime", "properties.grid:code",
                                   "properties.platform"], "exclude": ["assets", "links", "geometry"]}}
    out = []
    while True:
        request = urllib.request.Request(url, json.dumps(body).encode(), {"content-type": "application/json"})
        page = json.load(urllib.request.urlopen(request, timeout=50))
        for x in page["features"]:
            p = x["properties"]
            out.append((lake, p["datetime"], p["grid:code"], p["platform"], p["eo:cloud_cover"], x["id"]))
        following = [k for k in page.get("links", []) if k["rel"] == "next"]
        if not following or not page["features"]:
            return out
        body = following[0]["body"]


def fetch():
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        json.dump(sum(pool.map(scenes, LAKES), []), open(SOURCE / "s2.json", "w"))


def satellite():
    """Passes and clear passes per lake and month, on the grid square with most passes."""
    clear_limit = 20.0  # % of the scene under cloud
    found = collections.defaultdict(lambda: collections.defaultdict(dict))
    for lake, time, grid, _, cloud, _ in json.load(open(SOURCE / "s2.json")):
        days = found[lake][grid]
        days[time[:10]] = min(cloud, days.get(time[:10], 101.0))
    rows = []
    for lake in LAKES:
        grid = max(sorted(found[lake]), key=lambda g: len(found[lake][g]))
        table, last = collections.defaultdict(lambda: [0, 0, 0]), None
        for day, cloud in sorted(found[lake][grid].items()):
            row = table[day[:7]]
            row[0] += 1
            if cloud <= clear_limit:
                row[1] += 1
                date = datetime.date.fromisoformat(day)
                row[2] = max(row[2], (date - last).days if last else 0)
                last = date
        for y in (2023, 2024):
            for m in range(1, 13):
                rows.append((lake, y, m, *table[f"{y}-{m:02}"]))
    write("satellite-clear-views.csv", ["lake", "year", "month", "passes", "clear", "longest_wait_ended_days"], rows)


def drone():
    """Height error at the 66 check points per flight height and number of markers."""
    sheet = list(openpyxl.load_workbook(SOURCE / "gcp.xlsx", data_only=True).worksheets[0].iter_rows(values_only=True))
    head = sheet[1]
    checks = [r for r in sheet[2:] if r[5] == "Check"]
    rows = []
    for j, name in enumerate(head[:40]):
        m = re.fullmatch(r"(?:El_|Min_?)(\d+)m?_(\d+)G?C?P?", str(name))
        if not m:
            continue
        height, markers = int(m[1]), min(40, int(m[2]))
        # The authors dropped 75 m with 0 and 2 markers; with 3 the file repeats the 2-marker heights.
        if height == 75 and markers < 5:
            continue
        error = [r[j] - r[4] for r in checks if isinstance(r[j], (int, float))]
        rows.append((height, markers, len(error), round(math.sqrt(sum(e * e for e in error) / len(error)), 5),
                     round(statistics.mean(error), 5)))
    write("drone-survey-error.csv", ["height_m", "markers", "check_points", "rms_error_m", "mean_error_m"], sorted(rows))


def gravity():
    """Daily means of both gravimeters at Larzac, with the same tides and loads removed."""
    z = zipfile.ZipFile(SOURCE / "gravity.zip")
    folder = "AQGB_Paper_data_upload/Larzac/"
    steady = {}  # ten-minute values of the superconducting instrument
    for name in z.namelist():
        if "iGrav_treated/" not in name or not name.endswith(".TSF"):
            continue
        data = z.read(name).decode("latin1").split("[DATA]")[1]
        for line in data.splitlines():
            p = line.split()
            if len(p) > 18 and int(p[4]) % 10 == 0:
                v = [float(x) for x in p[6:18]]
                # residual, tides, pole tide, distant loads
                if max(v[5], v[8], v[9], v[11]) < 9999.0:
                    steady[tuple(map(int, p[:5]))] = (v[5], v[8], v[9], v[11])
    days = collections.defaultdict(list)
    for name in sorted(z.namelist()):
        if "Larzac/AQG-B/" not in name or not name.endswith("_0.csv") or "raw" in name:
            continue
        for r in csv.DictReader(io.StringIO(z.read(name).decode("utf-8", "replace"))):
            try:
                t = datetime.datetime.strptime(r["estimated measure date (utc)"] + r["estimated measure time (utc)"], "%Y/%m/%d%H:%M:%S")
                g = float(r["corrected vertical gravity (nm/s^2)"]) - 9803503000.0
                tide = float(r["delta_g_earth_tide (nm/s^2)"])
            except (KeyError, TypeError, ValueError):
                continue
            t += datetime.timedelta(minutes=5)
            key = (t.year, t.month, t.day, t.hour, t.minute // 10 * 10)
            if key in steady:
                residual, tides, pole, loads = steady[key]
                days[key[:3]].append((g + tide - tides - pole - loads, residual))
    rain = {}
    for line in z.read(folder + "corrections/rainfall/pluvio_l2_day_jasse_22.csv").decode().splitlines()[1:]:
        date, mm = line.split(";")
        rain[datetime.date.fromisoformat(date.strip()[:10])] = float(mm)
    rows = []
    for key, v in sorted(days.items()):
        # A day needs half its ten-minute values; the median guards against single failures.
        if len(v) >= 72:
            date = datetime.date(*key)
            rows.append((date.isoformat(), len(v), *(round(statistics.median(x), 1) for x in zip(*v)), round(sum(mm for d, mm in rain.items() if d <= date), 1)))
    write("quantum-gravity-days.csv", ["date", "values", "quantum_nm_s2", "superconducting_nm_s2", "rain_since_november_mm"], rows)


def bats():
    """Boxes and boxes with bats per 2 km square, type and age."""
    names = {"FLH14": "gable", "FGRH": "colony", "FKBet": "flat"}
    table = collections.defaultdict(lambda: [0, 0])
    for r in csv.DictReader(open(SOURCE / "bats.txt"), delimiter="\t"):
        square = (int(float(r["HW"]) // 2000), int(float(r["RW"]) // 2000))
        cell = table[square, names[r["Kastentyp"]], "old" if float(r["Alter"]) >= 5 else "new"]
        cell[0] += 1
        cell[1] += int(r["FM"])
    number = {s: i for i, s in enumerate(sorted({k[0] for k in table}), 1)}
    write("bat-boxes.csv", ["square", "type", "age", "boxes", "with_bats"],
          sorted((number[s], t, a, *v) for (s, t, a), v in table.items()))


def concrete():
    """Average strength per contribution, test and direction; small specimens over 20 days old."""
    db = sqlite3.connect(f"file:{SOURCE / 'concrete.db'}?mode=ro", uri=True)
    db.row_factory = sqlite3.Row
    rows = []
    for test, table, value, width in (("compression", "comp", "FCXN_VALUE", "WIDTH_VALUE"),
                                      ("bending", "flex", "F3PXNORF4PXN_VALUE", "WIDTH_D1_VALUE")):
        found = collections.defaultdict(list)
        for r in db.execute(f"select * from exp_{table}_sample_props_view"):
            who = re.match(r"EXP_[A-Z]+_(\d+_[a-z]+)_", r["NAME"])
            if None in (who, r[value], r["AGE"], r[width]) or float(r["AGE"]) <= 20 or float(r[width]) > 55:
                continue
            if r["PROCESSPARAMETERS"] in ("DEFAULT", "DEV1"):
                found[who[1], r["TESTORIENTATION"], r["PROCESSPARAMETERS"]].append(float(r[value]))
        for (who, direction, process), v in sorted(found.items()):
            if len(v) >= 3:
                rows.append((test, who, direction.lower(), "delayed" if process == "DEV1" else "usual", len(v),
                             round(statistics.mean(v), 2), round(statistics.stdev(v), 2)))
    write("printed-concrete-strength.csv", ["test", "contribution", "direction", "process", "specimens", "mean_mpa", "sd_mpa"], rows)


def checks():
    """High-hazard US dams per state and owner: which safety steps are on record."""
    grace = 0.25  # years a report may take
    date = lambda s: datetime.datetime.strptime(s, "%m/%d/%Y").date() if s else None
    table = collections.defaultdict(lambda: [0] * 12)
    with open(SOURCE / "nid.csv", encoding="utf-8-sig", errors="replace") as f:
        next(f)
        for r in csv.DictReader(f):
            if r["Hazard Potential Classification"] != "High" or r["Is Associated Structure?"] == "Yes":
                continue
            c = table[r["State"], r["Primary Owner Type"] or "Not Listed"]
            rating = r["Condition Assessment"]
            poor, sound = rating in ("Poor", "Unsatisfactory"), rating in ("Satisfactory", "Fair")
            plan = r["EAP Prepared"] == "Yes"
            every, last, asof = float(r["Inspection Frequency"] or 0), date(r["Last Inspection Date"]), date(r["Data Last Updated"])
            known = every > 0 and last is not None and asof is not None
            late = known and (asof - last).days / 365.25 > every + grace
            twice = known and (asof - last).days / 365.25 > 2 * every + grace
            for k, yes in enumerate((True, known, known and not late, twice, plan, poor or sound, sound,
                                     known and not late and plan and sound, late and poor, late and sound,
                                     known and not late and poor, known and not late and sound)):
                c[k] += yes
    write("dam-safety-steps.csv", ["state", "owner", "dams", "interval_known", "inspected_in_time", "over_twice_the_interval",
          "emergency_plan", "rated", "satisfactory_or_fair", "all_three", "late_and_poor", "late_and_sound",
          "in_time_and_poor", "in_time_and_sound"],
          sorted((*k, *v) for k, v in table.items()))


STEPS = {"satellite": satellite, "drone": drone, "gravity": gravity, "bats": bats, "concrete": concrete, "checks": checks}
if sys.argv[2:] == ["fetch"]:
    fetch()
else:
    for step in sys.argv[2:] or STEPS:
        STEPS[step]()
