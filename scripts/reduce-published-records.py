#!/usr/bin/env python3
"""Reduce eight published data sets to the small tables in data/.

Usage: python3 -I scripts/reduce-published-records.py <download folder>

The folder must hold these files (addresses in data/README.md):
  sar_<SR_Ch1|SR_Sthd>_<LWG-I|LWG-T>.html   DART smolt-to-adult return reports
  conv_<1|3>_<no|only>.html                 DART conversion-rate reports
  radar.csv  wood.xlsx  lc3.xlsx  cosmos.zip  romandams.html
  nid.csv  bgcentres.txt  c17002.dat  b03002.dat
Needs numpy and openpyxl.
"""
import collections
import csv
import datetime
import html
import io
import math
import pathlib
import re
import sys
import zipfile

import numpy as np
import openpyxl

SOURCE = pathlib.Path(sys.argv[1])
DATA = pathlib.Path(__file__).resolve().parent.parent / "data"


def write(name, header, rows):
    with open(DATA / name, "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(header)
        w.writerows(rows)
    print(name, len(rows), "rows")


def number(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return None


def tables(name):
    text = (SOURCE / name).read_text(encoding="utf-8", errors="replace")
    for table in re.findall(r"(?s)<table.*?</table>", text):
        yield [[" ".join(html.unescape(re.sub(r"<[^>]+>", " ", c)).split())
                for c in re.findall(r"(?s)<t[hd].*?</t[hd]>", row)]
               for row in re.findall(r"(?s)<tr.*?</tr>", table)]


def fish():
    """Yearly counts of tagged fish; the last table of each report."""
    returns, passage = [], []
    for species, code, number_code in (("chinook", "SR_Ch1", 1), ("steelhead", "SR_Sthd", 3)):
        for route, a, b in (("river", "LWG-I", "no"), ("hauled", "LWG-T", "only")):
            rows = list(tables(f"sar_{code}_{a}.html"))[-1]
            smolts, adults = (next(i for i, h in enumerate(rows[0]) if h.startswith(p))
                              for p in ("Juvenile Detections", "Adult Detections"))
            for r in rows[1:]:
                # DART marks 2022 and later as possibly incomplete.
                if r[0].isdigit() and int(r[0]) <= 2021:
                    returns.append((species, int(r[0]), route, int(r[smolts]), int(r[adults] or 0)))
            rows = list(tables(f"conv_{number_code}_{b}.html"))[-1]
            for r in rows[1:]:
                m = re.fullmatch(r"(\d{4}) Total", r[0])  # "2025*" is provisional
                if m:
                    passage.append((species, int(m[1]), route, int(r[-6]), int(r[-5])))
    write("snake-river-fish-returns.csv", ["species", "year", "route", "young_fish", "adults_back"], sorted(returns))
    write("columbia-adult-fish-passage.csv", ["species", "year", "route", "at_bonneville", "at_mcnary"], sorted(passage))


def radar():
    """Sums over 20 equal groups of radar amount, odd and even rows apart."""
    with open(SOURCE / "radar.csv") as f:
        pairs = np.array([[float(v) for v in r] for r in list(csv.reader(f))[1:] if len(r) == 2 and all(r)])
    pairs = pairs[np.argsort(pairs[:, 1], kind="stable")]
    rows = []
    for k, group in enumerate(np.array_split(np.arange(len(pairs)), 20)):
        for half in (0, 1):
            g, r = pairs[group[group % 2 == half]].T
            rows.append((k, ("fit", "test")[half], len(g), *(round(v, 2) for v in (
                r.sum(), g.sum(), (r * r).sum(), (g * g).sum(), (g * r).sum()))))
    write("radar-against-gauge-sums.csv", ["group", "half", "pairs", "radar", "gauge", "radar2", "gauge2", "product"], rows)


def wood():
    rows, scale = [], None
    for r in list(openpyxl.load_workbook(SOURCE / "wood.xlsx", data_only=True).active.iter_rows(values_only=True))[3:]:
        scale = str(r[0]) if r[0] else scale
        width, froude, bulk, volume, fines, depth, rise = (number(r[k]) for k in (2, 4, 5, 6, 11, 12, 14))
        if None in (width, froude, bulk, volume, depth, rise) or min(froude, volume, rise) <= 0:
            continue
        rows.append((6 if "1:6" in scale else 30, *(round(v, 4) for v in (
            froude, volume / (width * depth ** 2), bulk, fines or 0.0, rise))))
    write("wood-jam-backwater.csv", ["scale", "froude", "wood_volume", "bulk_factor", "fines", "relative_rise"], rows)


def concrete():
    """Strength over that of the same paper's plain cement mortar."""
    papers = collections.defaultdict(list)
    for r in openpyxl.load_workbook(SOURCE / "lc3.xlsx", data_only=True)["Sheet1"].iter_rows(min_row=2, values_only=True):
        water, clinker, clay, stone, sand, age, strength = (number(r[k]) for k in (2, 3, 4, 8, 11, 52, 53))
        if None not in (water, clinker, clay, stone, age, strength):
            papers[r[0].strip()].append((water, clinker, clay, stone, sand, 90 if age == 91 else age, strength))
    rows = []
    for paper, mixes in sorted(papers.items()):
        plain = collections.defaultdict(list)
        for water, clinker, clay, stone, sand, age, strength in mixes:
            if clay == 0 and stone == 0 and clinker >= 0.85:
                plain[water, sand, age].append((clinker, strength))
        groups = collections.defaultdict(list)
        for water, clinker, clay, stone, sand, age, strength in mixes:
            if clay > 0 and stone > 0 and age in (3, 7, 28, 90) and (water, sand, age) in plain:
                c0, s0 = np.mean(plain[water, sand, age], axis=0)
                groups[round(clinker * 10), int(age)].append((clinker, clinker / c0, strength / s0))
        for (_, age), v in sorted(groups.items()):
            rows.append((paper, age, len(v), *(round(float(x), 3) for x in np.mean(v, axis=0))))
    write("lc3-strength-ratios.csv", ["paper", "days", "mixes", "clinker", "clinker_ratio", "strength_ratio"], rows)


def soil():
    """Soil samples around a neutron counter against the count of that day."""
    z = zipfile.ZipFile(SOURCE / "cosmos.zip")
    root = "COSMOS_Europe_Data/"
    read = lambda n: list(csv.reader(z.read(n).decode("utf-8-sig", "replace").splitlines()))
    info = read(root + "Additional_information.csv")
    info = {r[0]: r for r in info[1:]}
    counts = {n.split("/")[-1][:-4]: n for n in z.namelist() if "/processed" in n}

    def when(text):
        for form in ("%d.%m.%Y %H:%M", "%d.%m.%Y %H:%M:%S", "%d.%m.%Y", "%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M"):
            try:
                return datetime.datetime.strptime(text.strip(), form)
            except ValueError:
                pass

    def weighted(samples, density):
        """Weights by depth and distance after Schroen et al. (2017)."""
        water = np.mean([s[3] for s in samples])
        for _ in range(6):
            profiles = collections.defaultdict(list)
            for profile, r, depth, w in samples:
                profiles[profile].append((r, depth, w))
            top = bottom = 0.0
            for p in profiles.values():
                r = max(p[0][0], 0.5)
                reach = (8.321 + 0.14249 * (0.96655 + math.exp(-r / 100)) * (20 + water) / (0.0429 + water)) / density
                w = np.array([math.exp(-2 * d / reach) for _, d, _ in p])
                value = float(w @ [x[2] for x in p] / w.sum())
                far = (30 * math.exp(-r / 1.6) + math.exp(-r / 100)) * (1 - math.exp(-3.7 * r))
                top += far * value
                bottom += far
            water = top / bottom
        return water

    rows = []
    for name in sorted(n for n in z.namelist() if "/calibration_raw" in n and re.search(r"\d\.csv$", n)):
        station = re.sub(r"(KD|CD|RD)(?=\d)", lambda m: {"KD": "K", "CD": "C", "RD": "R"}[m[0]], name.split("/")[-1][:-4])
        if station not in counts or station not in info:
            continue
        days = collections.defaultdict(list)
        for r in read(name)[1:]:
            t = when(r[0]) if r else None
            if t and None not in [number(v) for v in r[2:5]]:
                days[t.date()].append((t, r[1], *(float(v) for v in r[2:5])))
        if len(days) < 2:
            continue
        density, carbon, lattice = (float(info[station][k]) for k in (3, 4, 5))
        table = read(counts[station])
        column = table[0].index("NeutronCount_Epithermal_MovAvg24h_corrected")
        hourly = {r[0][:13]: number(r[column]) for r in table[1:]}
        found = []
        for day, s in sorted(days.items()):
            near = [hourly.get((s[0][0] + datetime.timedelta(hours=h)).strftime("%Y-%m-%d %H"))
                    for h in sorted(range(-24, 25), key=abs)]
            near = [n for n in near if n]
            if len(s) >= 15 and near:
                found.append((station, day, len(s), density, round(carbon + lattice, 3),
                              round(near[0], 1), round(weighted([x[1:] for x in s], density), 4)))
        if len(found) > 1:
            rows += found
    write("neutron-soil-moisture-campaigns.csv",
          ["station", "date", "samples", "density", "bound_water", "neutrons", "water_by_mass"], rows)


def people():
    """Block groups by distance to the nearest listed high-hazard dam."""
    def acs(name, column):
        with open(SOURCE / name) as f:
            r = csv.reader(f, delimiter="|")
            k = next(r).index(column)
            return {x[0][9:]: (float(x[1]), float(x[k])) for x in r if x[0].startswith("1500000US")}
    income, white = acs("c17002.dat", "C17002_E008"), acs("b03002.dat", "B03002_E003")
    with open(SOURCE / "bgcentres.txt", encoding="utf-8-sig") as f:
        centres = [("".join(r[:4]), float(r[5]), float(r[6])) for r in list(csv.reader(f))[1:]]
    centres = [c for c in centres if c[0] in income and c[0] in white]
    dams = []
    with open(SOURCE / "nid.csv", encoding="utf-8-sig") as f:
        r = csv.reader(f)
        next(r)
        for d in csv.DictReader(f, fieldnames=next(r)):
            if d["Hazard Potential Classification"] == "High" and d["Latitude"]:
                dams.append((float(d["Latitude"]), float(d["Longitude"]),
                             d["Condition Assessment"] in ("Poor", "Unsatisfactory")))

    def unit(a):
        a = np.radians(np.array(a, float))
        return np.c_[np.cos(a[:, 0]) * np.cos(a[:, 1]), np.cos(a[:, 0]) * np.sin(a[:, 1]), np.sin(a[:, 0])]
    here = unit([c[1:] for c in centres])
    values = np.array([(white[c[0]][0], white[c[0]][0] - white[c[0]][1],
                        income[c[0]][0], income[c[0]][0] - income[c[0]][1]) for c in centres])
    state = np.array([c[0][:2] for c in centres])
    bands, rows = (0, 2, 5, 10, 25, 1e9), []
    for group, chosen in (("high_hazard", dams), ("high_hazard_poor_condition", [d for d in dams if d[2]])):
        there = unit([d[:2] for d in chosen])
        dot = np.concatenate([(here[i:i + 4000] @ there.T).max(1) for i in range(0, len(here), 4000)])
        km = 6371 * np.arccos(np.minimum(dot, 1))
        print(group, len(chosen), "dams")
        for s in sorted(set(state)):
            for low, high in zip(bands, bands[1:]):
                v = values[(state == s) & (km >= low) & (km < high)].sum(0)
                if v[0]:
                    rows.append((group, s, low, *(int(x) for x in v)))
    write("people-near-dams.csv", ["dams", "state", "from_km", "people", "not_white_nonhispanic", "income_known", "low_income"], rows)


def ancient():
    """Dams of the Wikipedia list that give height, thickness and length."""
    text = (SOURCE / "romandams.html").read_text(encoding="utf-8")
    text = re.sub(r'(?s)<span aria-hidden="true" style="visibility:hidden[^>]*>.*?</span>', "", text)
    text = re.sub(r"(?s)<sup.*?</sup>|<style.*?</style>|<!--.*?-->", "", text)
    tag = r"""<(?:[^>"']|"[^"]*"|'[^']*')*>"""  # attributes may hold ">"
    rows = []
    for table in re.findall(r"(?s)<table.*?</table>", text):
        for row in re.findall(r"(?s)<tr.*?</tr>", table):
            c = [" ".join(html.unescape(re.sub(tag, " ", x)).split()) for x in re.findall(r"(?s)<td.*?</td>", row)]
            if len(c) < 7:
                continue
            size = [number(v.strip("~?> ")) for v in c[:3]]
            if None not in size and "?" not in "".join(c[:2]):
                kind = next((k for k in ("buttress", "embankment", "arch", "gravity", "earth") if k in c[6].lower()), "other")
                rows.append((c[3], c[4], *size, "embankment" if kind == "earth" else kind))
    write("roman-dams.csv", ["name", "country", "height_m", "thickness_m", "length_m", "type"], rows)


for step in (fish, radar, wood, concrete, soil, ancient, people):
    step()
