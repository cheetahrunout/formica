#!/usr/bin/env python3
"""Do the checks work? Each case puts a fault back into a copy of the specs; the check
named must then fail and say so. A check that cannot fail is not a check.

    python3 spec/checks/selftest.py
"""
import os, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from common import ROOT

KEEP = ["spec", "docs/FORMICA2-PLAN.md", "docs/review-2026-12-22/evidence/A-world.md", "experiments/reference-v192/REFERENCE.md"]
P, W = "spec/parameters.toml", "spec/subsystems/03-worker-and-states.md"
# check, what it proves, file, old text, new text, words the check must print
CASES = [
    ("registry", "a name no registry entry has", "spec/subsystems/04-pheromone-and-home-marking.md", "below `FIELD_EPS`, a tenth", "below `FIELD_EPSILON`, a tenth", "`FIELD_EPSILON`, which is not in"),
    ("registry", "two values for one parameter", "spec/subsystems/15-environment.md", "| 190, swept 71 to 190", "| 130, swept 71 to 160", "`APHID_DENSITY` is 130"),
    ("registry", "an undecided value without a step", P, 'v2_step = "3b"\n', "", "does not name a step"),
    ("registry", "a parameter no rule reads", "spec/subsystems/16-movement-on-surfaces.md", "A tick is `MOTION_DT` motion-seconds. ", "", "no rule names `MOTION_DT`"),
    ("registry", "a decision listed under the wrong deadline", "spec/OPEN-DECISIONS.md", "D25, D38, D40, D43.", "D25, D38, D40, D42, D43.", "index 'Open, can wait'"),
    ("registry", "a spec that calls a decided item open", "spec/subsystems/18-homing-and-orientation.md", "the motion clock (OPEN-DECISIONS D42)", "some clock (OPEN-DECISIONS D42, not decided)", "calls D42 open"),
    ("states", "finding B1: no limit in the entrance passage", W, "| 15 | 2, 3, 4 | covered |", "| 15 | 2, 3, 4 | inside |", "state 3, between"),
    ("states", "v1.9.2's trap: hauling never ends", W, "| pellet | **limit**: drop hazard", "| pellet | drop hazard", "state 6, sky"),
    ("states", "rows out of order", W, "| 14 | 2, 3, 4 | sky |", "| 13 | 2, 3, 4 | sky |", "not numbered"),
    ("reach", "finding B3: a trail 2,200 workers cannot keep", P, "v2_value = 2820\n", "v2_value = 16.7\n", "a_colony_can_keep_one_trail"),
    ("reach", "finding B4: a home mark that fills up", P, "v2_value = 2000\n", "v2_value = 0.48\n", "home_mark_stays_below_its_cap"),
    ("reach", "finding D10: a hunger test without hunger", "spec/targets.md", "during the 60-day HUNGER arm", "during the 7-day HUNGER arm", "no longer says"),
    ("reach", "a repaired gap still listed", P, 'v2_value = 0.0207\n', 'v2_value = 0.0107\n', "now passes; take it out"),
    ("trivial", "finding C7: one worker counts as a colony", "spec/checks/trivial.py", "median([1] * 12) >= 8", "median([1] * 12) >= 1", "a cohort of 1"),
    ("trivial", "finding D11: judged before it can be run", "spec/targets.md", "- **Kind:** BIO (model claim) · **Gate:** 3h · **Rule:** MED for survival", "- **Kind:** BIO (model claim) · **Gate:** 3c · **Rule:** MED for survival", "T-3h-08 is judged at 3c"),
    ("trivial", "finding C5: a clock check called evidence", "spec/targets.md", "| T-3h-02 | check | - |", "| T-3h-02 | primary | no ants |", "T-3h-02 is true by construction"),
    ("trivial", "a target nobody gave a role", "spec/targets.md", "| T-3e-08 | reported | control |\n", "", "T-3e-08 is not in the index"),
    ("budget", "a cost that no longer fits its data", "spec/checks/budget.toml", "days = 6666", "days = 3333", "budget.py --write"),
    ("freeze", "a target loosened without an entry", "spec/targets.md", "  - (a), shrink-tracking is pass/fail: MED at most 1.3", "  - (a), shrink-tracking is pass/fail: MED at most 2.3", "T-3f-04 changed since the freeze"),
    ("freeze", "an old entry rewritten", "spec/targets.md", "**2026-12-22, T-INV-07.** Old: spoil may move", "**2026-12-22, T-INV-07.** Old: spoil could move", "an old entry of section 18"),
    ("reach", "a gap that outlived its step", "spec/checks/reach.toml", 'step = "0"', 'step = "3b"', "was to be repaired at step 3a"),
]

def run(case):
    check, what, path, old, new, words = case
    with tempfile.TemporaryDirectory() as d:
        for k in KEEP:
            src, dst = os.path.join(ROOT, k), os.path.join(d, k)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copytree(src, dst, ignore=shutil.ignore_patterns("__pycache__")) if os.path.isdir(src) else shutil.copy(src, dst)
        f = os.path.join(d, path)
        text = open(f, encoding="utf-8").read()
        if old not in text: return what, "the text to break is gone from %s: %r" % (path, old)
        open(f, "w", encoding="utf-8").write(text.replace(old, new, 1))
        out = subprocess.run([sys.executable, "-B", os.path.join(d, "spec/checks", check + ".py")], capture_output=True, text=True)
        if out.returncode != 1: return what, "%s.py did not fail" % check
        if words not in out.stdout: return what, "%s.py failed, but not for this: %s" % (check, out.stdout[-400:])
    return what, None

if __name__ == "__main__":
    bad = 0
    with ThreadPoolExecutor(4) as pool:
        for what, why in pool.map(run, CASES):
            print("%-4s %s%s" % ("FAIL" if why else "ok", what, "\n     - " + why if why else ""))
            bad += bool(why)
    sys.exit(1 if bad else 0)
