#!/usr/bin/env python3
"""Check the frozen builds in controls/ against the hashes recorded in CONTROLS.md.

    python3 tools/check_frozen.py

CONTROLS.md is the only place a hash is written down; this script reads it from
there. For each build it checks three things: the <script> block is the one that
was frozen, it is found by the same pattern harness.mjs uses, and it still
starts on the same line (the specs cite formica.html:LINE).
"""
import hashlib
import io
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BUILDS = ("formica-v1.1-legacy.html", "formica-global-legacy.html", "formica.html")
ROW = re.compile(r"^(formica[\w.-]*\.html)\s+([0-9a-f]{16})\S*\s+line (\d+)\s*$", re.M)
SCRIPT = re.compile(r"<scr" + r"ipt>([\s\S]*)</script>")   # as in harness.mjs


def main():
    text = io.open(os.path.join(ROOT, "CONTROLS.md"), encoding="utf8").read()
    want = {name: (digest, int(line)) for name, digest, line in ROW.findall(text)}
    bad = 0
    for name in BUILDS:
        if name not in want:
            print("FAIL  %s has no hash row in CONTROLS.md" % name)
            bad += 1
            continue
        s = io.open(os.path.join(ROOT, "controls", name), encoding="utf8", newline="").read()
        m = SCRIPT.search(s)
        if not m:
            print("FAIL  %s has no script block" % name)
            bad += 1
            continue
        got = (hashlib.sha256(m.group(1).encode("utf8")).hexdigest()[:16],
               s.count("\n", 0, m.start()) + 1)
        ok = got == want[name]
        bad += not ok
        print("%s  %-28s %s line %d%s" % ("ok  " if ok else "FAIL", name, got[0], got[1],
              "" if ok else "   expected %s line %d" % want[name]))
    for name in sorted(set(want) - set(BUILDS)):
        print("FAIL  CONTROLS.md lists %s, which this check does not know" % name)
        bad += 1
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
