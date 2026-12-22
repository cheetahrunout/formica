"""Do first-year workers live to the next aphid season? (finding B10, decisions X14, D47)

No ants: the written rules for patches (spec 15), metabolism and starvation
(specs 05, 14) and the temperature at 25 mm. Assumption, on the generous side: once a
worker is mature and any patch is alive she can fill crop and fat at once,
because a dozen workers need far less than one patch gives. `share` is the
share of first-year workers alive when aphids return.
Phase 0 is the summer temperature peak. Stdlib only.
"""
import math, random
random.seed(3)
Y = 365.0
def local(ph):                                      # 25 mm deep, wave ignored (changes nothing at 25 mm)
    return 16 + 9*math.cos(2*math.pi*ph) + 6*math.exp(-25/35) - 0.8
def act(T): return min(1.25, max(0.25, 0.25 + 0.75*(T - 10)/15))
START, STOP, END = -0.17, -0.02, 0.29               # establishment opens, closes; season ends
def patches():
    ps, t = [], START*Y
    while t < STOP*Y:
        if sum(b + l > t for b, l in ps) < 8 and random.random() < 0.05: ps.append((t, random.uniform(14, 70)))
        t += 0.1
    return max(min(b + l, END*Y) for b, l in ps)    # day the last honeydew ends, from the peak
def run(found, endow, first=36, spread=14, mature=2.5, full=2.6, n=12, seeds=400):
    fed = alive = tot = 0
    for _ in range(seeds):
        last = patches()
        for _ in range(n):
            t = found*Y + first + random.random()*spread
            s, m = endow, 0.0; got = False; ok = True
            while t < (1 + START)*Y:
                a = act(local(t/Y)); m += a*0.5
                if m > mature and t < last: s, got = full, True
                s -= 0.018*a*0.5
                if s <= 0:
                    s = 0
                    if random.random() < 0.02*a*0.5: ok = False; break
                t += 0.5
            fed += got; alive += ok; tot += 1
    return fed/tot, alive/tot
print("founding phase (date if the peak is 1 August) | stores at eclosion | share that ever feeds | share alive in spring")
for f, d in ((0.07, "27 Aug"), (0.0, "1 Aug"), (-0.05, "14 Jul"), (-0.08, "3 Jul")):
    for e in (0.0, 0.95):
        a, b = run(f, e); print(f"{f:+.2f} ({d:>6s}) | {e:4.2f} | {a:4.2f} | {b:4.2f}")
