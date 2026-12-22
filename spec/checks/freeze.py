#!/usr/bin/env python3
"""The targets are frozen. A target, a fixture or a pass rule changes only with an entry in
targets.md section 18 that names it (targets.md 1.1). frozen.toml holds a fingerprint of each.

    python3 spec/checks/freeze.py           test
    python3 spec/checks/freeze.py --write   take the new fingerprints; refused for anything
                                            that no new entry names
"""
import hashlib, os, re, sys
from common import Report, SPEC, data, read

def mark(s): return hashlib.sha256(" ".join(s.split()).encode()).hexdigest()[:16]

def parts():
    """{name: text}: every target by its id, every other section by its number."""
    text, log = read("targets.md").split("\n## 18. Changes\n")
    out = {}
    for block in re.split(r"(?m)^(?=#{2,4} )", text)[1:]:
        head = block.split("\n")[0]
        m = re.match(r"#### (T-[\w]+-\d+) ", head) or re.match(r"#{2,3} (\d+(?:\.\d+)?)", head)
        name = (m[1] if m[1].startswith("T-") else "section " + m[1]) if m else name
        if name == "section 1.11": block = re.sub(r"(?s)<!-- budget -->.*?<!-- /budget -->", "", block)
        out[name] = out.get(name, "") + block
    return out, re.split(r"(?m)^(?=\*\*\d{4}-\d\d-\d\d)", log)[1:]

def names(entry, part):
    """Does the entry's bold heading, or its list, name this part?"""
    return re.search(r"(?<![\w.-])%s(?![\w-]|\.\d)" % re.escape(part), " ".join(entry.split()), re.I) is not None

def main():
    now, log = parts(); have = data("frozen.toml") if os.path.exists(os.path.join(SPEC, "checks", "frozen.toml")) else None
    if "--write" in sys.argv:
        if have:
            new = log[have["entries"]:]
            changed = [p for p in sorted(set(now) | set(have["part"])) if mark(now.get(p, "")) != have["part"].get(p)]
            loose = [p for p in changed if not any(names(e, p) for e in new)]
            if loose: sys.exit("no new entry in section 18 names: " + ", ".join(loose))
        with open(os.path.join(SPEC, "checks", "frozen.toml"), "w", encoding="utf-8") as fh:
            fh.write("# Written by freeze.py --write. Do not edit by hand.\nentries = %d\nlog = \"%s\"\n\n[part]\n" % (len(log), mark("".join(log))))
            fh.writelines('"%s" = "%s"\n' % (p, mark(t)) for p, t in now.items())
        return True
    r = Report("no target changed without an entry in section 18")
    if not r.ok(have, "frozen.toml is missing"): return r.done()
    for p in sorted(set(now) | set(have["part"])):
        r.ok(p in now and mark(now[p]) == have["part"].get(p), "%s changed since the freeze. Add an entry to section 18 that names it, then run freeze.py --write" % p)
    r.ok(mark("".join(log[:have["entries"]])) == have["log"], "an old entry of section 18 was changed; entries are only added")
    r.ok(len(log) == have["entries"], "section 18 has a new entry; run freeze.py --write")
    return r.done()

if __name__ == "__main__": sys.exit(0 if main() else 1)
