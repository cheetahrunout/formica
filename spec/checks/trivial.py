#!/usr/bin/env python3
"""3.4 Can the target fail? Every target has a role in targets.md 1.12. Every one that
counts as evidence names a trivial model that must fail it, and for the primary
targets that model is run here, through the target's own pass rule, many times.
What nothing trivial fails is a check, not evidence.

    python3 spec/checks/trivial.py          test
    python3 spec/checks/trivial.py -v       also print each model's result
    python3 spec/checks/trivial.py --clock  print the table of targets.md section 12
"""
import math, random, re, sys
from statistics import median
from common import Report, read, registry, tables

R = registry()
v = lambda name: R[name]["v2_value"]
T = read("targets.md")
ROLES = ("primary", "reported", "check", "calibration", "selection", "convergence")
MODELS = ("no ants", "still", "random", "one ant", "rate", "v1.9.2", "control", "-")
STEPS = ["1", "3a", "3b", "3c", "3d", "3e", "3f", "3g", "3h", "3i", "5", "6"]
# the first step at which each fixture can be run
FROM = {"FOUND20": "3a", "CREW": "3b", "CREW-T": "3c", "HUNGER": "3b", "LAYER": "3e", "BLOCK": "3e", "COLUMN": "3f",
        "SLAB": "3b", "STD": "3e", "OFF": "3e", "WINTER": "3h", "QUEEN": "3h", "TY": "3i", "LIFE": "5"}
TRIES = 400

# ---- the pass rules of targets.md 1.7, for 12 runs unless given
def sign(x, need=10): return sum(a > 0 for a in x) >= need

def pair(d):
    """Exact one-sided Wilcoxon signed-rank test, p < 0.05, that d is above zero."""
    d = sorted((a for a in d if a), key=abs)
    n, w = len(d), sum(i + 1 for i, a in enumerate(d) if a > 0)
    ways = [1] + [0] * (n * (n + 1) // 2)
    for r in range(1, n + 1):
        for s in range(len(ways) - 1, r - 1, -1): ways[s] += ways[s - r]
    return n > 0 and sum(ways[w:]) / 2 ** n < 0.05

def corr(a, b):
    ma, mb = sum(a) / len(a), sum(b) / len(b)
    d = math.sqrt(sum((x - ma) ** 2 for x in a) * sum((y - mb) ** 2 for y in b))
    return sum((x - ma) * (y - mb) for x, y in zip(a, b)) / d if d else 0.0

# ---- trivial models
def clock(year, glass0, days=3000, dt=1 / 24):
    """No ants: the air over the year and the sand-glass of spec 12."""
    air = lambda d: v("SEASON.TMEAN") + v("SEASON.TAMP") * math.cos(2 * math.pi * (d - v("SEASON.PEAK")) / year)
    glass, chill, asleep, out = glass0, 0.0, False, []
    for i in range(int(days / dt)):
        t = i * dt; a = air(t)
        if asleep:
            chill += dt * (0.6 if a < v("CHILL_OPT_LO") else 1.0 if a <= v("CHILL_OPT_HI") else max(v("CHILL_WARM_FLOOR"), math.exp(-(a - v("CHILL_OPT_HI")) / 5)))
            if chill >= v("CHILL_NEED") and a >= v("WAKE_T"): asleep = False; glass = chill = 0.0; out.append(("wake", t, a))
        else:
            glass += dt
            if glass >= v("GLASS_LEN"): asleep = True; out.append(("sleep", t, a))
    return out

def spread(x, settled, f):
    """The value it settles at, or the range if it does not."""
    lo, hi = f % min(x), f % max(x)
    return f % x[-1] if settled or lo == hi else lo + " to " + hi

def clock_table():
    rows = []
    for year in (200, 250, 300, 365, 450, 550):
        ev = clock(year, v("Q_GLASS0")); on = [e for e in ev if e[0] == "sleep"]
        gaps = [b[1] - a[1] for a, b in zip(on[1:], on[2:])]
        temps = [e[2] for e in on[1:]]
        ok = all(abs(g / year - 1) <= 0.03 for g in gaps[-3:])
        rows.append("| %d | %s | %s | %s |" % (year, spread(temps, ok, "%.1f"), spread(gaps, ok, "%.0f"), "yes" if ok else "no"))
    return "\n".join(["| Year, days | Onset temperature of the air, °C | Onset to onset, days | Entrains |", "|---|---|---|---|"] + rows)

def noise(g, n): return [g.gauss(0, 1) for _ in range(n)]

def founding(g): return median([1] * 12) >= 8, "a cohort of 1"
def fixed_bouts(g): return sign([corr(noise(g, 80), noise(g, 80)) for _ in range(12)]), "unloading at a fixed rate"
def queen_unfed(g):
    days = v("Q_FAT0") / v("Q_BASAL")
    return days > 1100, "never fed, she lasts %.0f metabolic days of 1,100" % days
def no_difference(what): return lambda g: (pair(noise(g, 12)), what)
def steady_trips(g):
    def run():
        a, b = noise(g, 200), noise(g, 200)
        at = {lag: corr(a[max(0, -lag):200 - max(0, lag)], b[max(0, lag):200 - max(0, -lag)]) for lag in range(-30, 31)}
        best = max(at, key=lambda k: abs(at[k]))
        return 1 if at[best] > 0 and 0 <= best <= 10 else -1
    return sign([run() for _ in range(12)]), "trips at a steady rate"
def digs_steadily(g): return False, "at a steady rate the last quarter digs as fast as the first; it never nears a stop"
def digs_per_ant(g): return 100 / 50 > 3, "50 ants joined by 50 dig 2 times as fast, 3 needed"
_blob = {}
def digs_anywhere(g):
    """A region that grows at a random place on its edge: does the edge ever outgrow area^1.5?"""
    if "slope" not in _blob:
        r = random.Random(1); inside = {(0, 0)}; edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]; seen = set(edge); marks = []
        while len(inside) < 6000:
            i = r.randrange(len(edge)); edge[i], edge[-1] = edge[-1], edge[i]; x, y = edge.pop(); inside.add((x, y))
            for q in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if q not in inside and q not in seen: seen.add(q); edge.append(q)
            if len(inside) in (375, 750, 1500, 3000, 6000): marks.append((len(inside), len(edge)))
        _blob["slope"] = max(math.log(b[1] / a[1]) / math.log(b[0] / a[0]) for a, b in zip(marks, marks[1:]))
    return _blob["slope"] > 1.5, "its edge grows as area to the power %.2f at most, 1.5 needed" % _blob["slope"]
def dropped_anywhere(g):
    runs = [[sum(g.random() < g.random() for _ in range(200)) / 200 - 0.5 for _ in range(12)] for _ in range(3)]
    return all(sign(x) for x in runs), "put down without looking at the stage"
def wakes_with_the_air(g): return sign([corr(noise(g, 60), noise(g, 60)) for _ in range(12)]), "waking with the air, at any depth"
def nobody(g): return 0 >= 5, "0 of 6 colonies alive: there are no ants"
def one_tunnel(g): return 4.16 <= v("ENTRANCE_W") <= 7.86, "a tunnel as wide as the entrance, %.0f mm, 4.16 needed" % v("ENTRANCE_W")
def digs_a_ball(g):
    r = (7 / 88) ** (1 / 3)
    return r >= 0.8, "a ball has %.2f of its depth by day 7, 0.8 needed" % r

RUN = {"T-3a-04": founding, "T-3b-01": fixed_bouts, "T-3b-06": queen_unfed, "T-3c-01": no_difference("a walk that ignores trails"),
       "T-3c-06": no_difference("a walk that remembers nothing"), "T-3d-01": steady_trips, "T-3d-05": no_difference("brood that grows whatever it eats"),
       "T-3e-03": digs_steadily, "T-3e-04": digs_per_ant, "T-3e-06": digs_anywhere, "T-3g-01": dropped_anywhere,
       "T-3h-08": wakes_with_the_air, "T-3h-12": nobody, "T-6-02": one_tunnel, "T-6-04": digs_a_ball}

def target_texts():
    parts = re.split(r"(?m)^#### (T-[\w]+-\d+) ", T)
    return {parts[i]: re.split(r"(?m)^(?:---|## )", parts[i + 1])[0] for i in range(1, len(parts), 2)}

def main():
    texts, index, verbose = target_texts(), {}, "-v" in sys.argv
    r = Report("every target has one role, and what counts as evidence can fail")
    for row in tables(T, "Target"):
        if "Role" not in row: continue
        tid = row["Target"]
        r.ok(tid not in index, tid + " is in the index twice")
        index[tid] = row
        r.ok(row["Role"] in ROLES, "%s: no such role: %s" % (tid, row["Role"]))
        r.ok(row["Fails for"] in MODELS, "%s: no such trivial model: %s" % (tid, row["Fails for"]))
    for tid in sorted(set(texts) ^ set(index)): r.ok(False, tid + (" is not in the index" if tid in texts else " is in the index only"))
    main_ones = [t for t in index if index[t]["Role"] == "primary"]
    r.ok(10 <= len(main_ones) <= 15, "%d primary targets; X35 allows 10 to 15" % len(main_ones))
    r.ok(set(main_ones) == set(RUN), "primary targets and the models run here differ: %s" % sorted(set(main_ones) ^ set(RUN)))
    for tid, row in index.items():
        if tid not in texts: continue
        role, head = row["Role"], " ".join(texts[tid].split("- **Metric:**")[0].split())
        kind, rule = re.search(r"\*\*Kind:\*\* (\w+)", head), re.search(r"\*\*Rule:\*\* (.*)", head)
        if not r.ok(kind and rule, tid + ": no kind or rule"): continue
        kind, rule = kind[1], rule[1]
        r.ok((kind == "CONV") == (role == "convergence"), "%s is %s with role %s" % (tid, kind, role))
        r.ok(kind != "INV" or role == "check", "%s is true by construction (INV) but its role is %s" % (tid, role))
        for word in ("calibration", "selection"):
            r.ok(("**%s**" % word in head) == (role == word), "%s: heading and index disagree about %s" % (tid, word))
        only_reported = rule.startswith("REP")
        r.ok(role != "primary" or not only_reported, tid + " decides a release but has no pass rule")
        r.ok(role != "check" or not only_reported, tid + " is a check without a pass rule")
        if role in ("primary", "reported", "calibration") and not only_reported:
            r.ok(row["Fails for"] != "-", "%s counts for something, but no trivial model is named that fails it" % tid)
        gate = re.search(r"\*\*Gate:\*\* (\w+)", head)
        if not r.ok(gate and gate[1] in STEPS, "%s: gate is not a step" % tid): continue
        runs = re.search(r"\*\*Runs:\*\* (.*?)(?:;|\n- \*\*|\Z)", texts[tid], re.S)
        for name in re.findall(r"\b(%s)\b" % "|".join(sorted(FROM, key=len, reverse=True)), runs[1] if runs else ""):
            r.ok(STEPS.index(FROM[name]) <= STEPS.index(gate[1]), "%s is judged at %s, but %s can first be run at %s" % (tid, gate[1], name, FROM[name]))
    good = r.done()
    r = Report("the trivial models fail the primary targets")
    for tid, model in RUN.items():
        g = random.Random(tid); wins = 0
        for _ in range(TRIES):
            won, what = model(g); wins += won
        both = 1 - (1 - wins / TRIES) ** 2
        r.ok(both <= 0.15, "%s: a trivial model (%s) passes %.0f%% of the time" % (tid, what, 100 * both))
        if verbose: print("     %-8s passes %4.1f%% with its second run: %s" % (tid, 100 * both, what))
    good &= r.done()
    r = Report("the clock without ants passes the dormancy checks, so they are checks")
    r.ok(clock_table() in T, "targets.md section 12 does not show the table this script makes (--clock)")
    return good & r.done()

if __name__ == "__main__":
    if "--clock" in sys.argv: print(clock_table())
    else: sys.exit(0 if main() else 1)
