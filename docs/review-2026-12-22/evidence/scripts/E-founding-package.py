"""Plan item 7a, all changes together, in reviewer C's founding script.

One currency (K=4 crop units per old fat unit), hunger that keeps rising when
stalled, Q_CANNIB_EFF 1, content = egg cost + meals, upkeep from crop. Which
meal price gives a cohort of at least 8, at constant temperature and for a
queen founding on two different dates? Best case, as C-founding.py says:
every item is always in contact, so read the counts as upper estimates.
"""
import importlib.util, os
from math import cos, pi, exp
H = os.path.dirname(os.path.abspath(__file__))
def load(recycle_at):                                # Q_CANNIB_AT is a literal in C-founding.py
    src = open(os.path.join(H, "C-founding.py")).read(); old = "crop<.015"
    assert src.count(old) == 1
    s = importlib.util.spec_from_loader("f", None); f = importlib.util.module_from_spec(s)
    f.__file__ = os.path.join(H, "C-founding.py")
    exec(compile(src.replace(old, "crop<" + recycle_at), "C-founding.py", "exec"), f.__dict__); return f
def season(phase):                                   # local temperature at 25 mm, soil wave on
    z, dd = 25.0, 2240.0
    return lambda d: 16 + 9*exp(-z/dd)*cos(2*pi*(d/365 + phase) - z/dd) + 6*exp(-z/35) - 0.8
cases = (("20 C at the brood", lambda d: 20.0), ("24 C at the brood", lambda d: 24.0),
         ("founding at +0.07", season(0.07)), ("founding at -0.05", season(-0.05)))
print("workers by 30 days after the first, five seeds; halted = larvae stopped for winter")
for rule, at in (("Q_CANNIB_AT 0.015 as registered", ".015"), ("Q_CANNIB_AT = one meal", "meal")):
    f = load(at); print("\n" + rule)
    for meal in ((0.060, 0.045, 0.030) if at == ".015" else (0.0828, 0.070, 0.060, 0.050, 0.040)):
        for name, T in cases:
            rs = [f.run(T, k, eff=1.0, K=4.0, hunger="fix", meal=meal, days=110) for k in range(5)]
            n = [sum(e <= r["first"] + 30 for e in r["em"]) if r["first"] else 0 for r in rs]
            d = [round(r["first"], 1) for r in rs if r["first"]]
            print(f"meal {meal:.4f} | {name:18s} | workers {n} | first day {min(d, default=None)} | starved {[r['starv'] for r in rs]} | halted {[r['halted'] for r in rs]}")
print("\nThe registry's own units (K=1, meal 0.0207): how much of C1 and C2 is the gap between 0.015 and 0.0207?")
for hunger in ("asis", "fix"):
    for rule, at in (("0.015", ".015"), ("one meal", "meal")):
        f = load(at)
        for eff in (0.0, 0.5, 1.0):
            out = []
            for name, T in cases[:2]:
                rs = [f.run(T, k, eff=eff, K=1.0, hunger=hunger, meal=0.0207, days=110) for k in range(5)]
                out.append([sum(e <= r["first"] + 30 for e in r["em"]) if r["first"] else 0 for r in rs])
            print(f"hunger {'as written' if hunger == 'asis' else 'repaired  '} | recycle below {rule:8s} | eff {eff:.1f} | 20 C {out[0]} | 24 C {out[1]}")
print("\nThe package at one meal = 0.0828 crop, by Q_CANNIB_EFF")
f = load("meal")
for eff in (0.0, 0.25, 0.5, 0.75, 1.0):
    out = []
    for name, T in cases[:2]:
        rs = [f.run(T, k, eff=eff, K=4.0, hunger="fix", meal=0.0828, days=110) for k in range(5)]
        out.append([sum(e <= r["first"] + 30 for e in r["em"]) if r["first"] else 0 for r in rs])
    print(f"eff {eff:.2f} | 20 C {out[0]} | 24 C {out[1]}")
