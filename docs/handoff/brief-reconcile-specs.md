# Brief: reconcile the subsystem specs with 0.2 mm and the research

Launch as a subagent on Opus 5.5 at high effort. Paths are relative to the repo
root. This is the brief as given in the cloud session. The helper was stopped
before it edited anything.

---

You are revising specification documents for "Formica 2", a ground-up 3D
rebuild of an ant-colony simulator (Lasius niger). Nothing is coded yet.
Seventeen subsystem documents were written by several authors in parallel
BEFORE two things happened: (1) the spatial scale was changed, and (2)
literature research came back. Bring them into line and make them consistent.

## Read first
1. `spec/README.md` — shape and conventions. Units have CHANGED: lengths in mm;
   no rule may mention a voxel; geometry resolution is a parameter (default
   0.2 mm); a v1.x cell (5 px) maps to 2.5 mm, so v1.x px x 0.5 = mm.
2. `docs/FORMICA2-PLAN.md` — sections 2, 3 (3.1 to 3.4 rewritten for 0.2 mm),
   4, 8 and 15.
3. All of `spec/research/*.md`.
4. `spec/lessons.md` — canonical test names.
5. `spec/parameters.toml` — canonical parameter names.
6. `spec/subsystems/16` and `17` (already revised, read for consistency; do not
   edit), `18` and `19`.
7. If present, `docs/VOXEL-ENGINE-STUDY.md`, and follow it where it bears on a
   spec.

Edit in place: `spec/subsystems/01` through `15`, `18` and `19`.

## What to do
A. **Units.** Convert every length to mm on the new basis (v1.x px x 0.5 = mm;
   v1.x cells x 2.5 = mm). Remove "voxel" as a unit from every v2 rule,
   parameter and sense radius; where a rule counted cells (a 3x3 block, "per open
   voxel", "one voxel thick"), restate it as a length, area or volume and say
   so. Keep the v1.x px or cell value alongside. Leave "What v1.9.2 does"
   sections in v1.x units.
B. **World (01).** Geometry at 0.2 mm (a parameter), 2.56 m arena, rock cap,
   1 m of soil, sparse storage; the slab is a few mm thick between glass; a
   worker is a body about 4 mm long needing clearance. Founding chamber and
   shaft in mm and mm3, from research note 11; unsourced values are FREE.
C. **Digging and filling (07, 08).** A dig removes a pellet of declared volume
   in mm3, not a voxel. Local crowding as ants per mm2 or mm3 within a radius in
   mm. The topological safety test applies to placing a pellet-sized blob; say
   what must hold and flag what is unresolved. From notes 11 to 13: void per
   worker 0.04 to 0.08 cm3; tunnels 1.7 to 3.7 mm; chambers 4.4 to 7.6 mm;
   depth first then chambers; the cavity-to-branching transition; group digging
   rate; refill about 2% near the surface; churn benchmark 2.5 to 17%; and that
   no experiment shows a nest shrinking after population loss.
D. **Research corrections**, citing the note: 02 — the note-15 damped soil
   temperature wave as a proposal with its own control; 09 — lifespans from
   note 05 (Kramer et al. 2016, what "early" meant, size follows larval feeding,
   feeding-to-lifespan link FREE); 11 — no signalling cost (note 03); 15 —
   seasonal phenology, not temperature (note 06); 03, 06, 10, 11 — replace any
   brood odour field or queen gradient with the contact mechanisms of 18 and 19.
E. **Lesson names** from `lessons.md`; list missing ones, do not edit it.
F. **Parameter names** from `parameters.toml`; list new ones, do not edit it.
G. **Write `spec/OPEN-DECISIONS.md`**: every open question and cross-document
   contradiction across all nineteen documents, grouped by theme. For each: the
   question, documents touched, options, what the evidence says (cite the note),
   a recommended option, and whether it must be decided before phase 1, before
   phase 3, or can wait. Contradictions in their own section at the top. Cover
   at least the items listed in `docs/HANDOFF.md` section 7.

## Rules
- Do not resolve a contradiction silently; record it.
- Do not invent citations or biology.
- Keep every document in the README shape.
- Do not edit 16, 17, `spec/README.md`, the plan, `lessons.md`,
  `parameters.toml`, or anything outside `spec/`. Do not commit.
- Where a conversion makes a v1.x value implausible in real units, say so.

Report back: per document, the substantive changes; missing lesson names; new
parameter names; the five most consequential open decisions.
