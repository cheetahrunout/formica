"""Shared reading of the specs for the checks in this folder. Python 3.11+, stdlib only."""
import glob, os, re, sys, tomllib

SPEC = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
ROOT = os.path.dirname(SPEC)

def read(rel):
    with open(os.path.join(SPEC, rel), encoding="utf-8") as fh:
        return fh.read()

def data(name):
    with open(os.path.join(SPEC, "checks", name), "rb") as fh:
        return tomllib.load(fh)

def registry():
    """{v2 name: record}. Retired entries are left out. Several v1.x numbers may
    become one v2 parameter; they are merged, and "clash" lists what they disagree on."""
    out = {}
    for key, r in tomllib.loads(read("parameters.toml")).items():
        if r["status"] == "retired":
            continue
        r = {k: v for k, v in r.items() if k.startswith("v2_") or k in ("status", "owner", "subsystem")}
        name = r.get("v2_name", key)
        have = out.setdefault(name, {"keys": [], "clash": []})
        have["keys"].append(key)
        for k, v in r.items():
            if k in ("v2_value", "v2_unit", "v2_pending") and k in have and have[k] != v:
                have["clash"].append("%s: %r and %r" % (k, have[k], v))
            have.setdefault(k, v)
    return out

def every_name():
    """Every name the registry knows, v1.x and retired ones included."""
    s = set()
    for key, r in tomllib.loads(read("parameters.toml")).items():
        s.add(key); s.add(key.split(".")[-1])
        for k in ("v2_name", "v1_name"):
            if k in r: s.add(r[k])
        for k in ("replaced_by",):
            v = r.get(k, "")
            s.update(re.findall(r"[A-Z][A-Z0-9_]{2,}", v if isinstance(v, str) else " ".join(v)))
    return s

def subsystems():
    """{'07': (path, text)}"""
    return {os.path.basename(p)[:2]: ("subsystems/" + os.path.basename(p), read("subsystems/" + os.path.basename(p)))
            for p in sorted(glob.glob(os.path.join(SPEC, "subsystems", "[0-9]*.md")))}

def tables(text, first):
    """Rows (as {header: cell}) of every markdown table whose first header is `first`."""
    rows, head = [], None
    for line in text.split("\n"):
        if not line.startswith("|"):
            head = None; continue
        cells = [c.strip() for c in re.split(r"(?<!\\)\|", line.strip().strip("|"))]
        if head is None:
            head = cells; continue
        if set("".join(cells)) <= set("-: "):
            continue
        if head[0].lower() == first.lower():
            rows.append(dict(zip(head, cells)))
    return rows

class Report:
    """Collects failures. A check that looked at nothing is itself a failure."""
    def __init__(self, title): self.title, self.bad, self.n = title, [], 0
    def ok(self, cond, msg):
        self.n += 1
        if not cond: self.bad.append(msg)
        return cond
    def done(self):
        if self.n == 0: self.bad.append("nothing was checked")
        print("%-4s %s (%d checked)" % ("FAIL" if self.bad else "ok", self.title, self.n))
        for b in self.bad: print("     - " + b)
        return not self.bad
