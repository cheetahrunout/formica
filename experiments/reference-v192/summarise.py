#!/usr/bin/env python3
"""Summarise the v1.9.2 reference ensemble into REFERENCE.md.

Run from the repo root:  python3 experiments/reference-v192/summarise.py
Stdlib only, Python 3.8+. Every figure is a time average over a run or a
window, then a spread across seeds. Nothing here is a single sample.
"""
import glob, os, re, statistics as st, sys

D = os.path.dirname(os.path.abspath(__file__))
NAMES = ["in nest", "brood-carry", "explore", "follow trail", "recall memory",
         "return", "haul spoil", "seek dig face", "fetch meal", "deliver meal"]

def med(v): return st.median(v) if v else float("nan")
def rng(v, f="%.1f"):
    if not v: return "n/a"
    return (f + " (" + f + " to " + f + ")") % (med(v), min(v), max(v))

def read_log(path):
    """The build's own log: header comments, event lines, a column row, samples."""
    head, events, cols, rows = "", [], None, []
    with open(path) as fh:
        for line in fh:
            line = line.rstrip("\n")
            if not line: continue
            if line.startswith("#"):
                if not head: head = line
                m = re.match(r"#\s+([\d.]+)\t(.+)", line)
                if m: events.append((float(m.group(1)), m.group(2)))
                continue
            parts = line.split("\t")
            if cols is None:
                cols = parts; continue
            if len(parts) == len(cols):
                rows.append(dict(zip(cols, map(float, parts))))
    return head, events, rows

def read_table(path):
    cols, rows, head = None, [], ""
    with open(path) as fh:
        for line in fh:
            line = line.rstrip("\n")
            if line.startswith("#"):
                if not head: head = line
                continue
            if not line: continue
            parts = line.split("\t")
            if cols is None: cols = parts; continue
            rows.append(dict(zip(cols, parts)))
    return head, rows

def num(x):
    try: return float(x)
    except (TypeError, ValueError): return None

def lifetime(arm):
    out = []
    for path in sorted(glob.glob(os.path.join(D, "lifetime", "formica-ref-%s-seed*.tsv" % arm))):
        if path.endswith((".states.tsv", ".brood.tsv")): continue
        seed = re.search(r"seed(\d+)", path).group(1)
        head, events, rows = read_log(path)
        if not rows: continue
        r = {"seed": seed, "head": head}
        r["endDay"] = rows[-1]["day"]
        r["extinct"] = "colony extinct" in head
        pops = [x["pop"] for x in rows]
        r["peak"] = max(pops)
        r["peakDay"] = rows[pops.index(r["peak"])]["day"]
        # the colony's life: founding to the last sample with any worker
        alive = [x for x in rows if x["pop"] > 0]
        r["lastWorkerDay"] = alive[-1]["day"] if alive else 0.0
        r["meanPop"] = st.mean(x["pop"] for x in alive) if alive else 0.0
        r["emerged"] = rows[-1]["emerged"]; r["laid"] = rows[-1]["laid"]
        r["budget"] = rows[-1]["laid"] - rows[-1]["emerged"] - rows[-1]["bDied"] \
                      - rows[-1]["bEaten"] - rows[-1]["eggs"] - rows[-1]["larvae"] - rows[-1]["pupae"]
        # queen death: the first sample after which her metabolic age stops advancing
        qd = None
        for a, b in zip(rows, rows[1:]):
            if b["qAge"] <= a["qAge"]: qd = a["day"]; break
        r["queenDeath"] = qd
        def cpa(lo, hi):
            v = [x["cPerAnt"] for x in rows if lo <= x["day"] < hi and x["pop"] >= 10]
            return st.mean(v) if v else None
        r["cpaEarly"] = cpa(0, 730)
        r["cpaMid"] = cpa(730, r["peakDay"] + 1) if r["peakDay"] > 730 else None
        r["cpaLate"] = cpa(r["peakDay"] + 365, 1e9)
        r["fatCap"] = (sum(1 for x in alive if x["fatMean"] >= 1.599) / len(alive)) if alive else None
        r["stalled"] = (sum(x["stalled"] for x in alive) / max(1, sum(x["larvae"] for x in alive))) if alive else None
        r["active"] = 1 - st.mean(x["qDormant"] for x in rows if qd is None or x["day"] <= qd)
        dig, fill = rows[-1]["digs"], rows[-1]["fills"]
        r["churn"] = fill / dig if dig else None
        on = [d for d, t in events if t.startswith("DORMANCY")]
        off = [d for d, t in events if t.startswith("REACTIVATION")]
        r["onTemps"] = [float(re.search(r"at ([\d.]+)C", t).group(1)) for d, t in events if t.startswith("DORMANCY")]
        iv = []
        for o in on:
            prev = [x for x in off if x < o]
            if prev: iv.append(o - prev[-1])
        r["intervals"] = iv
        # state occupancy, weighted by workers present
        _, srows = read_table(path[:-4] + ".states.tsv")
        tot = [0.0] * 10; w = 0.0; late = [0.0] * 10; wl = 0.0; worst6 = 0.0
        for s in srows:
            p = num(s["meanPop"]) or 0.0
            if p <= 0: continue
            sh = [num(s["st%d" % i]) or 0.0 for i in range(10)]
            for i in range(10): tot[i] += sh[i] * p
            w += p
            if num(s["from"]) >= r["peakDay"]:
                for i in range(10): late[i] += sh[i] * p
                wl += p
            if p >= 20: worst6 = max(worst6, sh[6])
        r["states"] = [x / w for x in tot] if w else None
        r["statesLate"] = [x / wl for x in late] if wl else None
        r["worst6"] = worst6
        # brood radii, weighted by items observed
        _, brows = read_table(path[:-4] + ".brood.tsv")
        n = [0.0] * 3; rr = [0.0] * 3; ordered = 0; full = 0
        for b in brows:
            cnt = [num(b[k]) or 0.0 for k in ("nEgg", "nLarva", "nPupa")]
            rad = [num(b[k]) for k in ("rEgg", "rLarva", "rPupa")]
            for i in range(3):
                if rad[i] is not None: n[i] += cnt[i]; rr[i] += rad[i] * cnt[i]
            if all(x is not None for x in rad) and min(cnt) >= 50:
                full += 1
                if rad[0] < rad[2] < rad[1]: ordered += 1
        r["radii"] = [rr[i] / n[i] if n[i] else None for i in range(3)]
        r["broodObs"] = sum(n); r["ordered"] = ordered; r["fullWindows"] = full
        out.append(r)
    return out

def thermal():
    """Per build and year: steady-state spells across seeds (spell 1 is founding)."""
    res = {}
    for path in sorted(glob.glob(os.path.join(D, "thermal-year", "*.spells.tsv"))):
        m = re.search(r"(current|v11)-year(\d+)-seed(\d+)", path)
        build, year, seed = m.group(1), int(m.group(2)), m.group(3)
        head, rows = read_table(path)
        e = res.setdefault((build, year), {"seeds": 0, "iv": [], "amb": [], "cyc": [], "ants": [], "qAlive": 0})
        e["seeds"] += 1
        a = re.search(r"ants=(\d+)", head); q = re.search(r"queenAlive=(\w+)", head)
        if a: e["ants"].append(int(a.group(1)))
        if q and q.group(1) == "true": e["qAlive"] += 1
        for row in rows:
            if int(row["spell"]) < 2: continue
            if num(row["prevOffToOn"]) is not None: e["iv"].append(num(row["prevOffToOn"]))
            if num(row["onToOn"]) is not None: e["cyc"].append(num(row["onToOn"]))
            e["amb"].append(num(row["onAmb"]))
    pops = {}
    for path in sorted(glob.glob(os.path.join(D, "thermal-year", "logs", "formica-year*-seed*.tsv"))):
        year = int(re.search(r"year(\d+)", path).group(1))
        _, _, rows = read_log(path)
        if not rows: continue
        p = pops.setdefault(year, {"pop": [], "act": []})
        p["pop"].append(st.mean(x["pop"] for x in rows))
        p["act"].append(1 - st.mean(x["qDormant"] for x in rows))
    return res, pops

def main():
    L = []
    w = L.append
    w("# Reference ensemble: formica.html v1.9.2")
    w("")
    w("Generated by `summarise.py` from the runs in this directory. Do not edit by hand.")
    w("")
    w("Build: frozen `formica.html` v1.9.2, driven headless through `harness.mjs`.")
    w("Every figure is a time average within a run, reported as the median across")
    w("seeds with the range in brackets.")
    w("")
    arms = {a: lifetime(a) for a in ("seasonal", "warm")}
    w("## Lifetime arms")
    w("")
    w("One colony per seed from founding to extinction. Warm is a constant 22 C with seasons off.")
    w("")
    w("| Measure | Seasonal | Warm |")
    w("|---|---|---|")
    def row(label, fn, f="%.1f"):
        cells = []
        for a in ("seasonal", "warm"):
            v = [fn(r) for r in arms[a]]; v = [x for x in v if x is not None]
            cells.append(rng(v, f))
        w("| %s | %s | %s |" % (label, cells[0], cells[1]))
    w("| Runs | %d | %d |" % (len(arms["seasonal"]), len(arms["warm"])))
    w("| Ended in extinction | %d | %d |" % (sum(r["extinct"] for r in arms["seasonal"]), sum(r["extinct"] for r in arms["warm"])))
    row("Run length, days", lambda r: r["endDay"], "%.0f")
    row("Queen death, day", lambda r: r["queenDeath"], "%.0f")
    row("Last worker alive, day", lambda r: r["lastWorkerDay"], "%.0f")
    row("Peak workers", lambda r: r["peak"], "%.0f")
    row("Day of peak", lambda r: r["peakDay"], "%.0f")
    row("Mean workers while any alive", lambda r: r["meanPop"])
    row("Workers emerged, total", lambda r: r["emerged"], "%.0f")
    row("Eggs laid, total", lambda r: r["laid"], "%.0f")
    row("Brood budget residual", lambda r: r["budget"], "%.0f")
    row("Queen active fraction", lambda r: r["active"], "%.3f")
    row("Cells per ant, years 0-2", lambda r: r["cpaEarly"], "%.2f")
    row("Cells per ant, year 2 to peak", lambda r: r["cpaMid"], "%.2f")
    row("Cells per ant, more than a year past peak", lambda r: r["cpaLate"], "%.2f")
    row("Fills per dig", lambda r: r["churn"], "%.3f")
    row("Share of samples with mean fat at cap", lambda r: r["fatCap"], "%.3f")
    row("Stalled larvae, share of larva-samples", lambda r: r["stalled"], "%.3f")
    w("")
    w("### Share of worker time by state")
    w("")
    w("Weighted by workers present. *Late* is from the population peak onward.")
    w("")
    w("| State | Seasonal, whole life | Seasonal, late | Warm, whole life |")
    w("|---|---|---|---|")
    for i in range(10):
        c = []
        for a, key in (("seasonal", "states"), ("seasonal", "statesLate"), ("warm", "states")):
            v = [r[key][i] for r in arms[a] if r[key]]
            c.append(rng(v, "%.3f"))
        w("| %d %s | %s | %s | %s |" % (i, NAMES[i], c[0], c[1], c[2]))
    v = [r["worst6"] for r in arms["seasonal"]]
    w("")
    w("Highest 100-day share in state 6 (haul spoil) with at least 20 workers, seasonal: %s." % rng(v, "%.3f"))
    w("")
    w("### Brood distance from the brood centroid, px")
    w("")
    w("| Stage | Seasonal | Warm |")
    w("|---|---|---|")
    for i, nm in enumerate(("Egg", "Larva", "Pupa")):
        c = [rng([r["radii"][i] for r in arms[a] if r["radii"][i] is not None], "%.1f") for a in ("seasonal", "warm")]
        w("| %s | %s | %s |" % (nm, c[0], c[1]))
    s = arms["seasonal"]
    w("")
    w("Seasonal: %d item-observations in total; egg < pupa < larva held in %d of %d windows that had at least 50 of each stage."
      % (sum(r["broodObs"] for r in s), sum(r["ordered"] for r in s), sum(r["fullWindows"] for r in s)))
    w("")
    w("### Dormancy in the lifetime arms")
    w("")
    for a in ("seasonal", "warm"):
        iv = [x for r in arms[a] for x in r["intervals"]]
        t = [x for r in arms[a] for x in r["onTemps"][1:]]
        w("- **%s:** %d reactivation-to-onset intervals, %s days; onset temperature after the founding year %s C."
          % (a.capitalize(), len(iv), rng(iv), rng(t)))
    w("")
    res, pops = thermal()
    w("## Thermal-year arms")
    w("")
    w("1500 sim-days per run. Spell 1 (the founding year) is excluded.")
    w("")
    w("| Build | Year | Seeds | Queens alive at end | Events | Reactivation to onset, days | Onset temperature, C | Onset to onset, days |")
    w("|---|---|---|---|---|---|---|---|")
    for (build, year) in sorted(res):
        e = res[(build, year)]
        w("| %s | %d | %d | %d | %d | %s | %s | %s |" % (build, year, e["seeds"], e["qAlive"], len(e["iv"]),
          rng(e["iv"]), rng(e["amb"], "%.2f"), rng(e["cyc"])))
    w("")
    if pops:
        w("| Year | Runs | Mean workers | Queen active fraction | 195 / year |")
        w("|---|---|---|---|---|")
        for y in sorted(pops):
            w("| %d | %d | %s | %s | %.3f |" % (y, len(pops[y]["pop"]), rng(pops[y]["pop"]), rng(pops[y]["act"], "%.3f"), 195.0 / y))
        w("")
    open(os.path.join(D, "REFERENCE.md"), "w").write("\n".join(L) + "\n")
    print("\n".join(L))

if __name__ == "__main__":
    main()
