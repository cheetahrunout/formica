# Evidence behind the 2026-12-22 review

| File | What it is |
|---|---|
| `A-world.md` | World, digging, fill, movement, spoil: 19 findings with line references and arithmetic |
| `B-worker.md` | Worker states, fields, food, navigation: 18 findings |
| `C-brood-queen.md` | Brood, queen, dormancy, stores: 15 findings |
| `D-targets.md` | Targets, statistics, reference data, compute cost: 16 findings and a verdict per target |
| `scripts/` | The scripts that produced the numbers; the letter is the section |
| `results/` | Saved outputs: compute budget, last-egg runs of v1.9.2, benchmark |
| `bench/` | The Rust and JavaScript versions of the study's per-ant loop |

**Later than the reports:** `C-brood-queen.md` advises re-tuning the meal
price (C1, C2, C7). `scripts/E-founding-package.py` then found that the cause
is a gap between two thresholds (finding C16), and that closing it makes the
re-tuning unnecessary. `scripts/E-*.py` are the checks made while writing the
plan: field format, founding date, founding package.
`scripts/S-*.py` and `bench/src/bin/pose.rs` are checks made while carrying the
plan out, before the rule went into a spec: `S-settling.py` (does settling stop,
what slope does it give, is soil conserved when spoil is looser than soil) and
`pose` (can a three-bead ant turn a corner, reverse, and leave the founding
chamber; does the queen fit the shaft). Outputs: `results/S-settling.txt`,
`results/S-body-pose.txt`.

Line numbers refer to commit `f60703a`. "D7", "D26" and similar inside
these files are usually decisions in `spec/OPEN-DECISIONS.md`; in
`D-targets.md`, headings D1 to D16 are findings. `../FINDINGS.md` writes
"decision D26" where the difference matters.

Everything here is throwaway: it tests arithmetic and isolated rules, not a
colony, and it is **not** a start on the engine. The scripts need only the
Python standard library or Node 22 and run from anywhere:

```
python3 docs/review-2026-12-22/evidence/scripts/C-clock.py
node    docs/review-2026-12-22/evidence/scripts/D-qsol.mjs --gain=0 --seed=101 --days=700
node    docs/review-2026-12-22/evidence/scripts/D-lastegg.mjs --year=300 --seed=101 --days=1500
```

`P-page-check.cjs` also needs Playwright. The benchmark:

```
cd docs/review-2026-12-22/evidence/bench && cargo build --release
./target/release/bench 0.5 5000 300 dump-0.5.bin     # also writes the world
node ants.mjs dump-0.5.bin 0.5 300                   # same world, same start
GEOM=1 ...                                           # geometry only
./target/release/pose                                # the three-bead body check
```

The dumps (25 MB and 124 MB) are not committed; the first command rebuilds
them.
