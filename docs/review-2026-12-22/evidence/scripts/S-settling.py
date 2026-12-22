#!/usr/bin/env python3
"""Stage 2, item 2.2: does the settling rule stop, and does it give the slope asked for?

The rule under test (spec 17 steps 9 to 11):
  A loose-spoil voxel may move only to a free, supported place strictly lower
  than itself. It falls if nothing solid is under it. Otherwise it slides when,
  in one of 8 directions, the way out at its own level is free for k steps
  (up to 2 mm, and at least 4 voxels) and the landing place there is lower than
  itself by more than tan(repose) * distance + half a voxel. It takes the lowest landing place;
  ties by a keyed draw. Voxels blocked by a body stay on the active list.

Soil accounting: every voxel holds an integer number of ledger units. A full
spoil voxel holds round(units_per_voxel / bulk). A voxel is solid when it holds
at least half of a full one. Nothing else is ever rounded.
"""
import hashlib
import math
import sys
from concurrent.futures import ProcessPoolExecutor

UNIT = 64000                       # ledger units per mm3 of undisturbed soil
DIRS = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)]


def draw(*key):
    return hashlib.blake2b(repr(key).encode(), digest_size=8).digest()


class World:
    def __init__(s, res, repose, bulk, reach=None, tol=0.5):
        s.res, s.tan = res, math.tan(math.radians(repose))
        s.full = round(UNIT * res ** 3 / bulk)
        reach = max(2.0, 4 * res) if reach is None else reach
        s.K = max(1, int(reach / res + 1e-9))
        s.tol = tol
        s.c = {}                   # voxel -> units held, spoil only; floor is z < 0
        s.active, s.bodies, s.moves, s.n = set(), [], 0, 0

    def solid(s, v):
        return v[2] < 0 or 2 * s.c.get(v, 0) >= s.full

    def in_body(s, v):
        r = s.res
        p = ((v[0] + .5) * r, (v[1] + .5) * r, (v[2] + .5) * r)
        return any(sum((a - b) ** 2 for a, b in zip(p, q)) < rad * rad for q, rad in s.bodies)

    def wake(s, v):
        K = s.K
        for d in DIRS + [(0, 0)]:
            for k in range(0, K + 1):
                for z in range(v[2], v[2] + int(k * 1.5) + 3):
                    w = (v[0] + d[0] * k, v[1] + d[1] * k, z)
                    if w in s.c:
                        s.active.add(w)

    def landing(s, x, y, z):
        while not s.solid((x, y, z - 1)):
            z -= 1
        return z

    def target(s, v):
        """(place, blocked): where v goes, and whether a body is in the way."""
        x, y, z = v
        if not s.solid((x, y, z - 1)):
            t = (x, y, s.landing(x, y, z))
            return (None, True) if s.in_body(t) else (t, False)
        if not s.solid(v):
            return None, False     # crumbs too small to be solid rest where they are
        best, blocked = None, False
        for dx, dy in DIRS:
            h = math.hypot(dx, dy)
            for k in range(1, s.K + 1):
                w = (x + dx * k, y + dy * k, z)
                if s.solid(w):
                    break
                zz = s.landing(*w)
                if z - zz > s.tan * k * h + s.tol:
                    t = (w[0], w[1], zz)
                    if s.in_body(t):
                        blocked = True
                        continue
                    key = (zz, draw(s.n, v, t))
                    if best is None or key < best[0]:
                        best = (key, t)
        return (best[1] if best else None), blocked and best is None

    def settle(s, cap=10 ** 9):
        done = 0
        while s.active and done < cap:
            todo = sorted(s.active)
            stuck = set()
            s.active = set()
            for v in todo:
                if v not in s.c:
                    continue
                t, blocked = s.target(v)
                if t is None:
                    if blocked:
                        stuck.add(v)
                    continue
                assert t[2] < v[2], "a move must go down"
                s.n += 1
                u = s.c.pop(v)
                have = s.c.get(t, 0)
                put = min(u, s.full - have)
                s.c[t] = have + put
                if u - put:
                    s.c[v] = u - put
                s.moves += 1
                done += 1
                s.wake(v)
                s.wake(t)
            s.active -= stuck
            if not s.active:
                s.active = stuck
                break
        return done

    def drop(s, p, units, reach=1.5):
        """Fill the free supported voxels nearest p, outside bodies."""
        r = s.res
        z = s.landing(int(math.floor(p[0] / r)), int(math.floor(p[1] / r)), int(p[2] / r))
        c = (p[0], p[1], (z + .5) * r)
        R = int(reach / r) + 1
        x0, y0 = int(math.floor(p[0] / r)), int(math.floor(p[1] / r))
        cand = []
        for x in range(x0 - R, x0 + R + 1):
            for y in range(y0 - R, y0 + R + 1):
                for zz in range(max(0, z - R), z + R + 1):
                    d = (((x + .5) * r - c[0]) ** 2 + ((y + .5) * r - c[1]) ** 2 + ((zz + .5) * r - c[2]) ** 2)
                    if d <= reach * reach:
                        cand.append((round(d, 9), draw(s.n, x, y, zz), (x, y, zz)))
        cand.sort()
        s.n += 1
        plan, left = {}, units
        again = True
        while left and again:      # nearest supported place first, given what is already placed
            again = False
            for _, _, v in cand:
                have = s.c.get(v, 0) + plan.get(v, 0)
                if have >= s.full or (not s.solid(v) and s.in_body(v)):
                    continue
                b = (v[0], v[1], v[2] - 1)
                if not (s.solid(b) or 2 * (s.c.get(b, 0) + plan.get(b, 0)) >= s.full):
                    continue
                put = min(left, s.full - have)
                plan[v] = plan.get(v, 0) + put
                left -= put
                again = True
                break
        if left:
            return False           # refused: she keeps the load
        for v, u in plan.items():
            s.c[v] = s.c.get(v, 0) + u
        for v in plan:
            s.wake(v)
        return True

    def hanging(s):
        return sum(1 for v in s.c if s.solid(v) and not s.solid((v[0], v[1], v[2] - 1)))


def slope(w):
    """Angle of the flank: straight-line fit of column height on radius, middle of the pile."""
    top = {}
    for (x, y, z) in w.c:
        if w.solid((x, y, z)):
            top[(x, y)] = max(top.get((x, y), 0), z + 1)
    pts = [(math.hypot((x + .5) * w.res, (y + .5) * w.res), h * w.res) for (x, y), h in top.items()]
    H = max(h for _, h in pts)
    pts = [(r, h) for r, h in pts if .15 * H < h < .8 * H]
    n = len(pts); mr = sum(r for r, _ in pts) / n; mh = sum(h for _, h in pts) / n
    b = sum((r - mr) * (h - mh) for r, h in pts) / sum((r - mr) ** 2 for r, _ in pts)
    return math.degrees(math.atan(-b)), H


def case(a):
    kind, res, repose, bulk, pellets = a
    pel = 16000
    w = World(res, repose, bulk)
    if kind == 'cone':
        for i in range(pellets):
            assert w.drop((0.01, 0.01, 30.0), pel)
            w.settle()
        ang, H = slope(w)
        extra = "slope %.1f deg, height %.1f mm" % (ang, H)
    else:                          # spoil lies over a body, then she leaves
        for i in range(pellets):
            assert w.drop((0.01, 0.01, 30.0), pel)
            w.settle()
        w.bodies = [((x, 0.0, 0.6), 0.47) for x in (-0.8, 0.0, 0.8)]
        gone = [v for v in w.c if w.in_body(v)]
        taken = sum(w.c.pop(v) for v in gone)      # the space she lies in
        for v in gone:
            w.wake(v)
        w.settle()
        inside = sum(1 for v in w.c if w.solid(v) and w.in_body(v))
        wait, before = len(w.active), w.hanging()
        w.bodies = []
        w.settle()
        assert inside == 0 and w.hanging() == 0
        extra = "over a body: none inside her, %d hanging, %d on the waiting list; after she leaves: %d hanging" % (
            before, wait, w.hanging())
        assert sum(w.c.values()) + taken == pellets * pel
        w.c[None] = taken
    residual = sum(w.c.values()) - pellets * pel
    full = w.full
    return "%-5s res %.2f repose %d bulk %.2f (as built %.4f) pellets %d: moves %d, residual %d, %s" % (
        kind, res, repose, bulk, UNIT * res ** 3 / full, pellets, w.moves, residual, extra)


if __name__ == '__main__':
    jobs = [('cone', r, a, b, n) for r, n in ((0.25, 250), (0.5, 900), (1.0, 3500))
            for a, b in ((34, 1.0), (40, 1.0), (40, 1.3), (45, 1.0))]
    jobs += [('body', r, 40, b, 60) for r in (0.25, 0.5) for b in (1.0, 1.3)]
    with ProcessPoolExecutor(4) as ex:
        for line in ex.map(case, jobs):
            print(line, flush=True)
