#!/usr/bin/env python3
"""Check 3.3: in every state, in every place, with every load, something ends it.

    python3 spec/checks/states.py

Reads the transition table in spec 03. Covers the two worst traps of v1.9.2 (state 6
held 37.7% of worker time; outbound ants circled the mouth) and finding B1 (no limit
ran in the entrance passage).
"""
import re, sys
from common import *

COVERS = {"any": {"inside", "between", "sky"}, "sky": {"sky"}, "inside": {"inside"}, "covered": {"inside", "between"}}
SAYS = data("states.toml")
LOADS = {int(k): v for k, v in SAYS["states"].items()}

def main():
    r, path = Report("every state has a way out in every place, and the rows are in order"), "subsystems/03-worker-and-states.md"
    rows = tables(read(path), "#")
    if not r.ok(rows, path + " has no numbered transition table"): return r.done()
    r.ok([row["#"] for row in rows] == [str(i + 1) for i in range(len(rows))], "rows are not numbered 1 to %d in order" % len(rows))
    known, table = registry(), []
    for row in rows:
        n = row["#"]
        if row["From"] == "any": continue
        start = [int(x) for x in re.findall(r"\d", row["From"])]
        cond = {"sky": None, "covered": None}
        for place in ("sky", "covered"):
            m = re.search(r"(\d) if covered, else (\d)", row["To"])
            cond[place] = {int(m.group(1 if place == "covered" else 2))} if m else {int(x) for x in re.findall(r"(?<!\w)\d(?!\w)", re.sub(r"document \d+", "", row["To"]))}
        r.ok(row["Where"] in COVERS, "row %s: unknown place '%s'" % (n, row["Where"]))
        r.ok(cond["sky"] and all(s in LOADS for s in cond["sky"] | cond["covered"] | set(start)), "row %s: unknown state" % n)
        r.ok(row["Carrying"] == "any" or any(row["Carrying"] in LOADS[s] for s in start), "row %s can never apply: state %s never carries %s" % (n, row["From"], row["Carrying"]))
        limit = "**limit**" in row["What she senses"]
        for p in re.findall(r"`([A-Z][A-Z0-9_]+)", row["What she senses"]):
            r.ok(p in known, "row %s: `%s` is not in the registry" % (n, p))
        table.append((n, start, COVERS.get(row["Where"], set()), row["Carrying"], limit, cond))
    ends = {}
    for s in LOADS:
        for place in ("inside", "between", "sky"):
            for load in LOADS[s]:
                here = [t for t in table if s in t[1] and place in t[2] and t[3] in ("any", load)]
                lim = [t for t in here if t[4]]
                key, where = "%d %s" % (s, place), "covered" if place != "sky" else "sky"
                excused = key in SAYS["no_limit"]
                r.ok(lim or excused, "state %d, %s, carrying %s: no limit runs, so she may stay for ever" % (s, place, load))
                r.ok(not (lim and excused), "states.toml excuses '%s', which has a limit in row %s" % (key, lim and lim[0][0]))
                for t in lim:
                    r.ok(s not in t[5][where], "row %s: the limit leads back to state %d" % (t[0], s))
                    ends.setdefault((s, place), set()).update((x, place) for x in t[5][where])
    # following limits only, standing still, she ends in state 0 (under cover) or 5 (under open sky)
    for (s, place) in list(ends):
        seen, now = set(), {(s, place)}
        while now:
            seen |= now
            now = {y for x in now for y in ends.get(x, ())} - seen
        rest = {x for x in seen if x not in ends}
        r.ok(rest and all("%d %s" % x in SAYS["no_limit"] for x in rest), "state %d, %s: the limits lead round in a circle" % (s, place))
    entered = {x for t in table for v in t[5].values() for x in v}
    for s in LOADS:
        r.ok(s in entered, "state %d is never entered" % s)
    return r.done()

if __name__ == "__main__":
    sys.exit(0 if main() else 1)
