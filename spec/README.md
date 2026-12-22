# Formica 2 specification

This directory is what Formica 2 is built from. Nothing in `formica.html`
(v1.9.2, now in `controls/`) is ported; a rule exists in v2 because it is written here.

The plan this serves is `docs/FORMICA2-PLAN.md`. The decisions that shape every
document are in its sections 2 to 4 and 15: a 3D voxel world at 0.25 mm (ladder
1 / 0.5 / 0.25 mm, ensembles at 0.5 mm; OPEN-DECISIONS D57), behaviour
built in the full volume, local senses only, one thermal curve, conserved
stores, and new researched mechanisms wherever v1.x read a global.

## Contents

| File | What it is |
|---|---|
| `subsystems/NN-name.md` | One document per subsystem, in the shape below |
| `parameters.toml` | Every parameter: value, unit, evidence class, source, sweep range |
| `lessons.md` | Every changelog lesson as a named test |
| `research/*.md` | Literature notes with sources, written before a mechanism is designed |
| `targets.md` | What v2 is validated against, fixed before v2 output exists |

## Evidence classes

The same four the project already uses. Every claim about real animals carries
one.

| Mark | Meaning |
|---|---|
| `[E]` | Established in the literature. Needs a citation |
| `[C]` | Keeper consensus, weakly sourced |
| `[?]` | Contested, or varies between sources |
| `[FREE]` | Invented. A free parameter: declared, swept, never defended |
| `[sec]` | Known only through a search summary or another paper, not read in the original. A qualifier on the other classes, used in research notes and copied into specs |

A claim copied from the v1.x source, changelog or knowledge base keeps the class
it had there. A claim nobody has checked is marked `[unverified]` and is not a
basis for a design until it is.

## Shape of a subsystem document

Every file in `subsystems/` has these sections, in this order, with these
headings. Write "None." under a heading that does not apply; do not drop it.

```
# NN — Name

## Purpose
Two or three sentences: what this subsystem is for.

## What v1.9.2 does
The rule as the code actually implements it, verified against the file text,
with `formica.html:LINE` references. Include what it does wrong. This section
is a record, not a design.

## The v2 rule
What one individual senses and does, in numbered steps precise enough to
implement. No colony totals, no positions an ant could not sense, no state of
another individual read at a distance.

## What should emerge
The colony-level claim, and how it would be measured.

## Evidence
Each biological claim with its class and source.

## Parameters
Names as they appear in `parameters.toml`, with value, unit and class.

## Senses used
Each sense the rule reads and the radius it needs, in cm.

## Stores and budgets
Each quantity the rule creates, moves or destroys, and the budget it belongs to.

## States and exits
Any state this rule can put an individual in, how she leaves it, and the
longest she should plausibly stay.

## Lessons
Changelog entries that apply here, by the test name in `lessons.md`.

## 3D notes
What is different in a volume from the v1.x cross-section, and what is unknown.

## Control
The rule variant that would falsify the emergence claim.

## Open questions
Anything undecided, and what would decide it.
```

## Conventions

- **Units.** Lengths in millimetres. No rule may mention a voxel: geometry
  resolution is a parameter on the ladder 1 / 0.5 / 0.25 mm (default 0.25 mm
  for watched and architecture runs, 0.5 mm for ensembles unless the
  convergence study shows a result moves; OPEN-DECISIONS D57). **A v1.x cell is 5 px and maps to
  2.5 mm**, so a v1.x pixel distance is multiplied by 0.5 to get millimetres.
  (v1.x claimed about 1 cm per cell; `docs/FORMICA2-PLAN.md` section 3.1 gives
  the evidence for 2.5 mm.) Development time in sim-days. Motion time in
  motion-seconds, with 3,000 motion-seconds per sim-day (`DAY_SECONDS`; v1.x
  used 14) as the declared compression, a convergence parameter checked
  against real-time runs (OPEN-DECISIONS D7). Temperatures in degrees C. State which clock every duration is
  in.
- **Worker states** keep their v1.x numbers for traceability: 0 in nest,
  1 brood-carry, 2 explore, 3 follow trail, 4 recall memory, 5 return,
  6 haul spoil, 7 seek dig face, 8 fetch meal, 9 deliver meal.
- **v1.x line references** are to `formica.html` at v1.9.2
  (`<script>` hash and first line in `CONTROLS.md`; whole-file sha256 beginning
  `146bdc4d95587ef6` when the specs were written, before the page's text was
  corrected on 2026-12-22 without moving a line).
- **"Local"** means within a sense's declared maximum radius. A rule that needs
  more than contact or antennal range has to justify it under *Senses used* or
  use the ant's own memory instead.
- **"Contact"** means the gap between two body outlines (capsules for ants,
  declared shapes for brood and food items) is at most `CONTACT_GAP`, 1 mm by
  default, for every kind of body including the queen; never centre to centre
  (OPEN-DECISIONS X27). For two workers this is about 4 mm centre to centre
  end to end (`CONTACT_R`, derived).
- **Do not tidy v1.x behaviour into the v2 rule silently.** If the v2 rule
  differs from what v1.9.2 does, say so and say why.
