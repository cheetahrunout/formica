#!/usr/bin/env python3
"""Check 3.1: the specs, parameters.toml and OPEN-DECISIONS.md say the same thing.

    python3 spec/checks/registry.py
"""
import re, sys
from common import *

ALLOW = data("names.toml")
R, S = registry(), subsystems()
STEPS = ["1", "3a", "3b", "3c", "3d", "3e", "3f", "3g", "3h", "3i"]
WORD = r"(?<![\w.])[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+\b|(?<![\w.])[A-Z]{4,}\b"
UNITS = [("mm3", r"mm3|mm³"), ("mm2", r"mm2|mm²"), ("m2", r"\bm2|\bm²"), ("mm", r"\bmm\b"),
         ("motion-s", r"motion-s\b|motion-seconds?\b"), ("sim-day", r"sim-days?|metabolic days?"),
         ("degree-day", r"degree-days?"), ("rad", r"\brad\b|radians?"), ("C", r"°C|\bC\b")]

def units(text):
    found = set()
    for name, pat in UNITS:
        if re.search(pat, text):
            found.add(name); text = re.sub(pat, " ", text)
    return found

def numbers(text):
    text = re.sub(r"(\d) x 10\^(-?\d+)", r"\1e\2", text.replace("−", "-"))
    text = re.sub(r"\b1/(\d+)", lambda m: "%.6f" % (1 / int(m.group(1))), text)
    return [float(x.replace(",", "")) for x in re.findall(r"(?<![\w.])-?\d[\d,]*(?:\.\d+)?(?:e-?\d+)?|(?<![\w.])\.\d+", text)]

def rule_text(text):
    """A document without its Parameters section."""
    return re.sub(r"(?ms)^## Parameters$.*?(?=^## |\Z)", "", text)

def names():
    r, known = Report("every parameter a spec names is in the registry"), every_name()
    for k, (path, text) in S.items():
        for w in {w for code in re.findall(r"`([^`\n]+)`", text) for w in re.findall(WORD, code)}:
            r.ok(w in known or w in ALLOW["not_parameters"], "%s names `%s`, which is not in parameters.toml" % (path, w))
    return r.done()

def reads():
    r = Report("every parameter in the registry is read by a rule")
    text = "\n".join(rule_text(t) for _, t in S.values())
    for n, rec in R.items():
        seen = [x for x in [n] + rec["keys"] if re.search(r"(?<![A-Z0-9_])%s(?![A-Z0-9_])" % re.escape(x.split(".")[-1]), text)]
        r.ok(seen or n in ALLOW["unread"], "no rule names `%s`" % n)
        if seen: r.ok(n not in ALLOW["unread"], "`%s` is read; take it out of names.toml [unread]" % n)
    return r.done()

def values():
    r = Report("specs and registry give the same value and unit")
    for k, (path, text) in S.items():
        for row in tables(text, "Name"):
            own = [n for n in re.findall(r"`([A-Z][A-Z0-9_]+)`", row["Name"]) if n in R]
            if len(own) != 1: continue
            n, rec = own[0], R[own[0]]
            cell = row.get("v2") or row.get("v2 value") or row.get("v2 default") or ""
            said, have = numbers(re.sub(r"documents? [\d, and]+|step \d+|D\d+|X\d+|T-\w+-\d+", "", cell)), rec.get("v2_value")
            if isinstance(have, (int, float)) and not isinstance(have, bool) and said and "same" not in cell and not re.match(r"(owned by )?document", cell):
                r.ok(any(abs(x - have) <= 1e-4 * max(1, abs(have)) for x in said), "%s: `%s` is %s there and %s in the registry" % (path, n, cell[:60], have))
            unit = row.get("Unit", "")
            if unit and unit != "as above" and rec.get("v2_unit"):
                a, b = units(unit), units(rec["v2_unit"])
                if n not in ALLOW["units_differ"]:
                    r.ok(a == b, "%s: `%s` is in %s there and in %s in the registry" % (path, n, unit[:50], rec["v2_unit"][:50]))
    return r.done()

def undecided():
    r = Report("one value each; what is undecided names its step, and phase 1 needs none of it")
    for n, rec in R.items():
        r.ok(not rec["clash"], "`%s` has two entries that disagree: %s" % (n, "; ".join(rec["clash"])))
        r.ok(rec["status"] != "unresolved", "`%s` has no v2 fate" % n)
        if isinstance(rec.get("v2_value"), list): r.ok(n in ALLOW["arrays"], "`%s` has a range where a rule needs one number" % n)
        if "v2_pending" in rec:
            r.ok(rec.get("v2_step") in STEPS[1:], "`%s` is undecided and does not name a step after phase 1" % n)
        else:
            r.ok("v2_step" not in rec, "`%s` names a step but nothing is pending" % n)
            r.ok("v2_value" in rec or "v2_note" in rec, "`%s` has no value, and does not say why" % n)
    return r.done()

def decisions():
    r, text = Report("the decision index, the entries and the specs agree"), read("OPEN-DECISIONS.md")
    part = {k for k in re.findall(r"[XD]\d+", re.search(r"(?s)\*\*Stored form decided.*?\n\n", text).group(0))}
    state = {}
    for body in re.split(r"(?m)^(?=#{3,4} [XD]\d+\.)", text)[1:]:
        k = re.match(r"#+ ([XD]\d+)", body).group(1)
        r.ok(k not in state, "%s has two entries" % k)
        when = re.search(r"\*\*Decide:\*\* ([^\n]*)", body)
        if k not in part and re.search(r"\*\*(Decided|Answered)", body): state[k] = "decided"
        elif when: state[k] = "part" if k in part else re.match(r"before phase \d|can wait|(.*)", when.group(1)).group(0)
        else: r.ok(k == "D31", "%s has neither a deadline nor a decision" % k); state[k] = "decided"
    heads = {"Open, before phase 1": "before phase 1", "Open, before phase 3": "before phase 3", "Stored form decided, the rest open before phase 3": "part",
             "Open, can wait": "can wait", "Decided or answered": "decided"}
    for head, st in heads.items():
        m = re.search(r"(?s)\*\*%s\*\* — (.*?)\n\n" % re.escape(head), text)
        if not r.ok(m, "the index has no line '%s'" % head): continue
        listed, real = set(re.findall(r"[XD]\d+", m.group(1))), {k for k, v in state.items() if v == st}
        r.ok(listed == real, "index '%s': listed but not so %s; missing %s" % (head, sorted(listed - real), sorted(real - listed)))
    r.ok("before phase 1" not in state.values(), "still open before phase 1: %s" % [k for k, v in state.items() if v == "before phase 1"])
    docs = {p: t for p, t in S.values()}
    docs.update({p: read(p) for p in ("targets.md", "parameters.toml", "README.md")})
    docs["../docs/FORMICA2-PLAN.md"] = read("../docs/FORMICA2-PLAN.md")
    for p, t in docs.items():
        flat = re.sub(r"\s+", " ", t)
        for m in re.finditer(r"\b([XD]\d+)\b(?=(?: is| are)?[ ,(]{1,3}(?:still )?(?:open\b|not decided|undecided))", flat):
            if m.group(1) in state:
                r.ok(state[m.group(1)] != "decided", "%s calls %s open: ...%s..." % (p, m.group(1), flat[max(0, m.start() - 40):m.end() + 30]))
    for n, rec in R.items():
        for k in re.findall(r"\b[XD]\d+\b", rec.get("v2_pending", "")):
            r.ok(state.get(k) != "can wait", "`%s` is needed at step %s and waits for %s, which 'can wait'" % (n, rec.get("v2_step"), k))
    return r.done()

if __name__ == "__main__":
    sys.exit(0 if all([f() for f in (names, reads, values, undecided, decisions)]) else 1)
