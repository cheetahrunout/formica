#!/usr/bin/env python3
"""What the targets cost, from budget.toml, as the table of targets.md 1.11.

    python3 spec/checks/budget.py           test that targets.md shows this table
    python3 spec/checks/budget.py --write   put the table there
    python3 spec/checks/budget.py -v        every line, dearest first
"""
import re, os, sys
from common import Report, SPEC, data, read, registry

B, M = data("budget.toml"), data("budget.toml")["machine"]
C = B["colony"]
STEPS = ["1", "3a", "3b", "3c", "3d", "3e", "3f", "3g", "3h", "3i", "5"]

def days(run, peak):
    """(low, high) days on the whole machine at a colony peak of `peak` workers."""
    w = run["workers"]
    n = (C[w] * peak / C["reference_peak"] if isinstance(w, str) else w) + M["fixed_ants"]
    ticks = run["runs"] * run["days"] * (M["real_clock"] if run.get("real") else M["clock"]) / M["motion_dt"]
    lo, hi = M["speed"]["%g" % run.get("res", 0.5)]
    return ticks * n / hi / 86400, ticks * n / lo / 86400

def span(a, b): return "%.1f" % ((a + b) / 2) if b < 1 else "%.0f to %.0f" % (a, b) if b >= 3 else "%.1f to %.1f" % (a, b)

def table():
    rows = ["| Step | Runs | Sim-days | " + " | ".join("Days, peak {:,}".format(p) for p in C["peaks"]) + " |", "|---|---|---|" + "---|" * len(C["peaks"])]
    def line(name, runs, bold=""):
        cells = [span(sum(days(x, p)[0] for x in runs), sum(days(x, p)[1] for x in runs)) for p in C["peaks"]]
        rows.append("| " + " | ".join(bold + c + bold for c in [name, "{:,}".format(sum(x["runs"] for x in runs)), "{:,}".format(sum(x["runs"] * x["days"] for x in runs))] + cells) + " |")
    for s in STEPS: line(s, [x for x in B["run"] if x["step"] == s])
    line("all", B["run"], "**")
    return "\n".join(rows)

if __name__ == "__main__":
    t = read("targets.md"); block = re.compile(r"(<!-- budget -->\n).*?(\n<!-- /budget -->)", re.S)
    if "--write" in sys.argv:
        new, n = block.subn(lambda m: m[1] + table() + m[2], t); assert n == 1, "no budget block"
        open(os.path.join(SPEC, "targets.md"), "w", encoding="utf-8").write(new)
    elif "-v" in sys.argv:
        for x in sorted(B["run"], key=lambda x: -days(x, 1320)[1]): print("%-3s %4d x %5d days  %6.1f to %6.1f  %s" % (x["step"], x["runs"], x["days"], *days(x, 1320), x["what"]))
        print(table())
    else:
        r = Report("targets.md shows the budget this data gives")
        r.ok(table() in t, "run spec/checks/budget.py --write")
        r.ok({x["step"] for x in B["run"]} == set(STEPS), "a step has no runs, or a run has no step")
        reg = registry()
        r.ok(abs(M["motion_dt"] - eval(str(reg["MOTION_DT"]["v2_value"]))) < 1e-4 and M["clock"] == reg["DAY_SECONDS"]["v2_value"], "tick or clock differ from the registry")
        sys.exit(0 if r.done() else 1)
