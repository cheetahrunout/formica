# Checks on the specification

Run on every push. Standard library, Python 3.11 or later, a few seconds in all.

```
for f in registry reach states trivial budget freeze selftest; do python3 spec/checks/$f.py; done
```

| Script | Question | Data beside it |
|---|---|---|
| `registry.py` | Do specs, registry and decisions agree, and has phase 1 a value for all it reads? | `names.toml` |
| `reach.py` | Can every rule fire? Sums over the registry's values. `-v` prints them | `reach.toml`: facts pinned to a line of text, and the known gaps with the step that repairs each |
| `states.py` | Has every worker state a way out in every place, loaded or not? Reads the table in spec 03 | `states.toml` |
| `trivial.py` | Can the target fail? Runs a trivial model through the pass rule of every primary target. `-v` prints them | the role table in `spec/targets.md` 1.12 |
| `budget.py` | What do the targets cost? `--write` puts the table into `spec/targets.md` | `budget.toml` |
| `freeze.py` | Did a target change without an entry in section 18? `--write` takes over a change that has one | `frozen.toml`, written by the script |
| `selftest.py` | Do the checks work? Puts known faults back into a copy, one at a time | |

- **When a check fails, repair the spec, not the check.** A known gap may be listed in
  `reach.toml`, with the step that will close it; the check then fails when the gap is
  closed and still listed, or when `[now] step` has passed that step.
- **Move `[now] step` in `reach.toml`** as phase 3 goes on.
- **A new check comes with a case in `selftest.py`** that makes it fail.
