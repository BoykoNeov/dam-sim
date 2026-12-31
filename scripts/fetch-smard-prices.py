#!/usr/bin/env python3
"""Hourly German day-ahead prices (SMARD series 4169) reduced to the statistics
the spot-price model is fitted to and tested against.

Writes data/german-hourly-price-statistics-2019-2026.csv and prints the averages
over the fitting years, which are the constants in crates/dam-core/src/prices.rs.
Source: Bundesnetzagentur | SMARD.de, CC BY 4.0."""
import csv, datetime, json, statistics as st, sys, urllib.request
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from zoneinfo import ZoneInfo

BASE = "https://www.smard.de/app/chart_data/4169/DE/"
YEARS, FIT = range(2019, 2027), (2019, 2021, 2023, 2025)
OUT = Path(__file__).resolve().parent.parent / "data/german-hourly-price-statistics-2019-2026.csv"


def get(name):
    for attempt in range(4):
        try:
            with urllib.request.urlopen(BASE + name, timeout=30) as r:
                return json.load(r)
        except OSError:
            if attempt == 3:
                raise


def statistics(days, year):
    """All values are fractions of the year's mean price."""
    hours = sorted(v for d in days.values() for v in d.values())
    mean, n = st.mean(hours), len(hours)
    level = {k: st.mean(d.values()) / mean for k, d in days.items()}
    keys = sorted(days)
    summer = [k for k in keys if 90 <= k < 273]
    winter = [k for k in keys if not 90 <= k < 273]
    lev = [level[k] for k in keys]
    trend = [st.mean(lev[max(0, i - 30):i + 31]) for i in range(len(lev))]
    fast = [a - b for a, b in zip(lev, trend)]
    weekend = lambda k: (datetime.date(year, 1, 1) + datetime.timedelta(k)).weekday() >= 5
    wk = st.mean(level[k] for k in keys if weekend(k)) - st.mean(level[k] for k in keys if not weekend(k))
    season = st.mean(level[k] for k in winter) - st.mean(level[k] for k in summer)
    shape = {name: [st.mean(days[k][h] / mean - level[k] for k in ks if h in days[k])
                    for h in range(24)] for name, ks in (("summer", summer), ("winter", winter))}
    rest = [days[k][h] / mean - level[k] - shape["summer" if 90 <= k < 273 else "winter"][h]
            for k in keys for h in days[k]]
    fast_sd, all_sd = st.pstdev(fast), st.pstdev(lev)
    row = {
        "year": year, "hours": n, "mean_eur_mwh": mean, "variation": st.pstdev(hours) / mean,
        "negative_hours": sum(v < 0 for v in hours),
        "top_10pct_mean": st.mean(hours[-n // 10:]) / mean,
        "top_42pct_mean": st.mean(hours[-int(n * .42):]) / mean,
        "weekend_minus_weekday": wk, "winter_minus_summer": season,
        "daily_sd": max(fast_sd ** 2 - wk ** 2 * 10 / 49, 0) ** .5,
        "daily_autocorrelation": sum(a * b for a, b in zip(fast, fast[1:])) / len(fast) / fast_sd ** 2,
        "slow_sd": max(all_sd ** 2 - fast_sd ** 2 - season ** 2 / 4, 0) ** .5,
        "hourly_sd": st.pstdev(rest),
    }
    for name, values in shape.items():
        row |= {f"{name}_h{h:02d}": v for h, v in enumerate(values)}
    return row


def main():
    stamps = [t for t in get("index_hour.json")["timestamps"] if t >= 1545000000000]
    with ThreadPoolExecutor(6) as pool:
        weeks = list(pool.map(lambda t: get(f"4169_DE_hour_{t}.json")["series"], stamps))
    years = defaultdict(lambda: defaultdict(dict))
    for t, v in (x for week in weeks for x in week):
        if v is not None:
            d = datetime.datetime.fromtimestamp(t / 1000, ZoneInfo("Europe/Berlin"))
            years[d.year][d.timetuple().tm_yday - 1][d.hour] = v
    rows = [statistics(years[y], y) for y in YEARS]
    with OUT.open("w", newline="") as f:
        w = csv.DictWriter(f, rows[0], lineterminator="\n")
        w.writeheader()
        w.writerows({k: round(v, 4) if isinstance(v, float) else v for k, v in r.items()} for r in rows)
    fit = [r for r in rows if r["year"] in FIT]
    mean = {k: round(st.mean(r[k] for r in fit), 3) for k in rows[0]}
    for name in ("summer", "winter"):
        print(name, [mean.pop(f"{name}_h{h:02d}") for h in range(24)])
    print({k: v for k, v in mean.items() if k not in ("year", "hours")})


if __name__ == "__main__":
    sys.exit(main())
