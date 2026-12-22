# Open decisions — Formica 2, phase 0

Every open question and cross-document contradiction found while reconciling
subsystem documents 01–15, 18 and 19 with the 0.2 mm geometry and the research
notes. Compiled from six parallel reconciliation passes plus the v1.9.2
reference ensemble, on the workstation, 2026-12-13. Covers every item in
`docs/handoff/2026-12-13.md` section 7.

How to read an entry: **Kind** is *contradiction* (two documents, or a document
and the evidence, disagree) or *open* (nothing decides it yet). **Decide**
is when it must be settled: *before phase 1*, *before phase 3*, or *can wait*.
Where reconciliation passes recommended different options, every
recommendation is recorded; none was resolved silently. Evidence classes
follow `spec/README.md`; "FREE" means no source decides it. Arithmetic marked
as such was not run.

Contradictions come first, then open questions by theme. The table below
indexes everything by when it must be decided, which is the order to put them
to the owner.

## Index by deadline

**Open, before phase 1** — none.

**Open, before phase 3** — X3, X4, X5, X7, X8, X12, X13, X18, X19, D1, D10,
D12, D13, D14, D17, D18, D19, D20, D21, D23, D28, D29, D30, D32, D33, D36, D37,
D39, D41, D44, D45, D49, D52, D54, D58.

**Stored form decided, the rest open before phase 3** — X15, D5, D35, D51.

**Open, can wait** — X20, X21, X22, X23, X24, X25, X26, X30, D15, D22, D24,
D25, D38, D40, D43.

**Decided or answered** — X1, X2, X6, X9, X10, X11, X14, X16, X17, X27, X28, X29,
X31, X32, X33, X34, X35, X36, X37, X38, X39, X40, X41, D2, D3, D4, D6, D7, D8, D9, D11,
D16, D26, D27, D31, D34, D42, D46, D47, D48, D53, D55, D56, D57.

An entry is decided when it has a line "Decided" or "Answered". "Applied: not
yet" means the specs do not say it yet; the step that will is named there. The
index is checked against the entries by `spec/checks/` (review plan, stage 3).

---

## Decided

Taken on 2026-12-13, all before phase 1. "Owner" means put to the owner as a
question; research notes cited were written to answer the owner's follow-up
questions.

| Item | Decision | By |
|---|---|---|
| D5 Contact radius | one contact rule, about 4 mm worker–worker; rates re-derived; refined by X27 (gap between outlines, `CONTACT_GAP` 1 mm) | owner |
| D7 Pellets vs clock | more motion-time per sim-day: `DAY_SECONDS` 3,000 (from 14), checked against real-time (86,400) runs of the founding and first digging weeks; a convergence parameter like resolution | owner |
| X11 Open sky | hemisphere open-sky sense | owner |
| X17 In-nest navigation | memory of a few places plus contact marks at junctions, gravity for up/down | owner, after note 02 addendum |
| Load drop (X6) | measured *L. niger* drop hazard, no timeout; slope-crest rule outside | owner, after note 18 |
| X6 / D8 Closures | allowed; ants dig through; no clearance guard; closures logged | owner, after note 18 |
| X9 Soil wave | on by default in v2.0 | owner |
| D2 Entrance | arena centre, about 3 mm (2.5–5 swept, refined by D55); extra entrances may emerge | owner, after note 19 |
| D3 Queen size | from Seifert 1992 (note 19) | owner chose research |
| D4 Soil depth | 1 m, floor contact logged | owner |
| D9 Brood size | declared per stage, [C] defaults, swept | owner |
| X10 Function name | `activity` | main session |
| D11 Mark strip | 2.5 mm default, body width swept | main session |
| X28 Rock cap | removed; soil to the surface; entrances anywhere | owner |
| X27 Contact geometry | gap between body outlines ≤ `CONTACT_GAP` 1 mm; `Q_REACH` retired (D27) | owner |
| X29 Place memory | remembered junction choices; no computed direction | owner, after note 02 second addendum |
| D53 Sky axis | world up, by gravity | owner |
| D55 Entrance neck | none: one 3 mm shaft, entrance included | owner, after note 19 |
| D56 Body sizes | worker `BODY_R` 0.47 mm; queen 9 mm long (7–10); brood width 0.5 × length (0.3–0.7) | owner, after note 19 |
| D57 Resolution | ladder 1 / 0.5 / 0.25 mm (was 1 / 0.5 / 0.2); finest level 0.25 mm for watched and architecture runs; ensembles at 0.5 mm unless convergence shows a result moves | owner, after the voxel study |

**Spec and plan changes the 2026-12-13 decisions required (made since):** spec 17 and 03 —
replace the haul timeout with the drop hazard and add obstruction digging;
spec 08 — drop the body-clearance check (D8) and the settling exemption
wording (X6); plan §9 — the new invariant; spec 01 — entrance and queen
dimensions; spec 02 and plan §3.4 — soil wave on by default; specs 16, 07, 08
— `activity`; spec 18 and 06 — in-nest navigation; plan §3.3/§3.8 and the voxel
study — the time-compression factor (D7).

**Taken on 2026-12-22**, with the review plan (`docs/review-2026-12-22/PLAN.md`
section 2), which the owner accepted as a whole:

| Item | Decision | By |
|---|---|---|
| X31 Pose | three beads at standing height; turns on the spot; holes rounded up | owner |
| X32 Edits and spoil | soil counted in units; `drop`; settling that must stop | owner |
| X33 Marks | 32-bit steps of 10^-6 per mm2, a decay pass every 60 motion-seconds | owner |
| X34 Rest | a drawn time, drawn again when something changes | owner |
| D35, D51 Fill (Q5) | stored as its own material | owner |
| D6 Ground reach | contact at the head | owner |
| X15, D42 Trail and home mark (Q9) | motion clock; trail 2,820 motion-seconds; the home mark's cap out of reach, its values before phase 3 | owner |
| D46 Colony size (Q1) | what 190 aphids per m2 feed, up to about 1,300; one run at 5,000 | owner |
| D47, X14 Founding (Q3) | mid-July; workers eclose empty | owner |
| D26, X1 Queen's budget (Q4) | crop units for all; upkeep in every phase | owner |
| D34 What makes an ant dig (Q6) | how crowded she was in the last hour | owner |
| X16 Trip limits | keyed to open sky | owner |
| X35 Deciding targets (Q2) | 10 to 15 | owner |
| X36 Dormancy step (Q7) | colony results that can fail | owner |
| X37 First cohort (Q8) | median of at least 8 | owner |
| X38 Walking (Q11) | free in 2.0, stated openly | owner |
| X39 Page text (Q10) | may be corrected; the script may not | owner |
| X40 Looking about her | sky and passages once every 2 mm of path | step 5.5, open to the owner |
| X41 Who acts first | an order drawn anew each tick | step 5.5, open to the owner |

---

## Contradictions

### X1. The established queen has no energy budget
- **Kind:** contradiction — v1.x comments (`formica.html:1748-1752`,
  `:2046-2049`) say a warm winter costs the queen "full metabolic rate"; the
  code charges her nothing after founding.
- **Documents:** 11, 14, 05, 12; plan §4 ("her stores obey the same budget as
  everyone's").
- **Question:** What does v2 charge an established and a dormant queen, and
  from which store?
- **Evidence:** `queen.fat` is written at `:1716` and `:1724` (founding only)
  and at `:1774`, which only increases it. A phase-1 queen cannot starve. The
  warm arm's queen lives alone from about day 700 to day 3990; in the seasonal
  arm one of 12 seeds lost its last worker on day 4670 and its queen lived
  alone to day 5881. No measurement of queen metabolic rate; `Q_BASAL` is FREE
  and was set for founding.
- **Options:** (a) `Q_BASAL` × activity, from crop then fat, in every phase,
  with the worker starvation hazard; (b) the same with fat paying first;
  (c) the v1.x behaviour, kept only as a *free queen* control.
- **Recommended:** (a), with (c) as the control that attributes upkeep against
  ageing.
- **Decide:** before phase 3.
- **Decided, 2026-12-22:** (a), everything in crop units, upkeep charged in every phase (owner, with the review plan, Q4;
  with D26). The free queen stays as the control.
- **Applied:** not yet; step 3a (plan item 7a).

### X2. The published dormancy interval was read from a flag that flips by construction
- **Kind:** contradiction — presented as a finding; true by construction.
- **Documents:** 12, 13; plan §8 targets; `lessons.md`
  (`dormancy_interval_survives_rescaled_year`).
- **Question:** How is dormancy onset measured, in v2 and in the reference?
- **Evidence:** 195.0 d in all 180 seasonal lifetime events and 196.0 d in every
  thermal-year arm (`experiments/reference-v192/REFERENCE.md`), all read from
  `queen.dormant`. At years of 300 days and below the thermal stop had already
  ended laying before the flag flipped (HANDOFF §6), so the double dissociation
  is clean only at 365, 450 and 550 days.
- **Options:** (a) the flag, as v1.9.2; (b) the last egg before a halt of 5 or
  more days, each onset attributed to the clock or to the thermal stop, with
  the flag kept as an invariant only.
- **Recommended:** (b) — the only measure under which the clock claim can fail.
  The reference events at 300 days and below must be re-measured before they
  become a target.
- **Decide:** before phase 3.
- **Correction, 2026-12-22 (review finding D4).** The reason above is wrong at 300
  days: the clock ended laying there too. And option (b) as worded also catches
  ordinary pauses, most of which hold no flag.
- **Decided, 2026-12-22:** (b), with a definition that works: onset is the last egg
  before the no-laying spell of at least 5 days that contains the `dormant` flag. It is
  the clock's if the flag follows within 2 sim-days, otherwise the cold's or, in warm
  air, hunger's (owner, with the review plan, item 4.4).
- **Measured on v1.9.2** (six seeds per year length, `run-lastegg.mjs`): the clock's
  share is 24 of 24 at 300 days, 18 of 18 at 365, 15 of 18 at 450, 12 of 12 at 550 and 6 of 18 at 250.
- **Applied:** spec 12; `spec/targets.md` section 12.

### X3. "The nest must not ratchet" is a design goal, not biology
- **Kind:** contradiction.
- **Documents:** 08, 07; plan §8 ("cells per ant, late: must not reproduce");
  `lessons.md` (`nest_volume_tracks_population_both_ways`).
- **Evidence:** research note 13: every published experiment adds ants; none
  shows a nest shrinking after population loss. The ratchet has no field datum
  either way.
- **Options:** (a) keep shrink-tracking as a pass/fail target; (b) split it:
  "no growth while the colony shrinks" is the target, "returns toward its
  earlier volume" is reported.
- **Recommended:** (b).
- **Decide:** before phase 3. See D32 for where fill could come from.

### X4. The early cells-per-ant target is not what v1.9.2 does, and depends on slab thickness
- **Kind:** contradiction.
- **Documents:** 07, 01; plan §3.1 and §8 ("cells per ant, early 2.5 to 3.6";
  "the slab lands in the v1.x band").
- **Evidence:** the reference ensemble gives 6.38 cells per ant in years 0–2,
  4.08 from year 2 to the peak and 14.06 more than a year past it — never
  2.5–3.6. A v1.x cell is 15.625 mm³ in plan §3.1 but 31.25 mm³ as a footprint
  in a 5 mm slab, so "cells per ant" changes meaning with slab thickness.
  Research note 11: 0.04–0.08 cm³ of void per worker.
- **Options:** (a) the v1.x claimed band; (b) restate the target in mm³ per
  worker against note 11; (c) the ensemble's values; (d) a 2.5 mm slab to match
  plan §3.1 (barely clears a 4 mm worker).
- **Recommended:** (b).
- **Decide:** before phase 3.

### X5. The churn benchmark is a range, not 2.5%
- **Kind:** contradiction.
- **Documents:** 08; plan phase 3f ("churn against the 2.5% benchmark");
  `lessons.md`.
- **Evidence:** note 13: 2.5% in *P. badius* (Tschinkel, Rink & Kwapich 2015) is
  a minimum, counting colour-boundary sand only; 17% in *T. septentrionalis*.
- **Options:** (a) 2.5% alone; (b) 2.5–17%, reported under both definitions.
- **Recommended:** (b).
- **Decide:** before phase 3.

### X6. Do spoil drops and settling pass the topology safety test?
- **Kind:** contradiction.
- **Documents:** 08, 17 (step 12); plan §9 ("every open voxel reachable from
  the entrance").
- **Question:** Settling (exempt under 17) and timeout drops can close a
  passage; plan §9 says that never happens.
- **Options:** (a) drops and settling pass the test — which removes the
  guaranteed exit from state 6; (b) they are exempt, and the invariant becomes
  "reachable through open space or loose spoil".
- **Recommended:** (b).
- **Decide:** before phase 1.
- **Decided, 2026-12-13:** spoil drops and settling are not tested, and closures are allowed: a passage closed by spoil, fill or collapse is dug through by ants whose way it blocks (owner, after research note 18). The plan §9 invariant becomes: no ant or item ever inside solid, and closures are logged with their duration. Drops follow the measured *L. niger* hazard, not a timeout (see the load-drop decision in the table above).

### X7. Dig at recessed or projecting faces?
- **Kind:** contradiction — v1.x and research note 12 disagree internally.
- **Documents:** 07; note 12.
- **Evidence:** v1.x digs the soil with the fewest open neighbours (recessed).
  Note 12 renders Sudd (1969) as "more open neighbours raises grab
  probability" (projecting); the source supports both.
- **Options:** (a) recessed; (b) projecting; (c) the sign swept as a variant.
- **Recommended:** (a) as default, with (c).
- **Decide:** before phase 3.

### X8. Founding shaft open or plugged
- **Kind:** contradiction.
- **Documents:** 01 (open, as v1.9.2), 18 ("sealed or nearly so"), 07, 11.
- **Evidence:** claustral founding with the queen sealed in is [E] (knowledge
  base §7). No research note covers the plug. A plug cannot be dug through
  before excavation exists (phase 3e), and foraging (3c) comes first.
- **Options:** (a) open; (b) plugged with loose spoil the first workers must
  dig through; (c) open until phase 3e, then (b) as default if it founds as
  reliably.
- **Recommended:** spec 01 recommends (c); spec 18 recommends (a) with (b) as a
  standing test. Compatible: open by default, plugged tested from 3e.
- **Decide:** before phase 3.

### X9. Damped soil wave: phase 10 or now
- **Kind:** contradiction.
- **Documents:** 02, 10, 12, 13, 14; plan §3.4 and phase 10.
- **Evidence:** plan §3.4 defers seasonal damping to phase 10 with real
  conduction. Note 15: the analytic wave is closed-form (damping depth
  1.85–2.24 m, lag 26–31 d per metre) and the only sourced driver for depth
  questions. Note 14: no downward winter migration can emerge without it.
- **Options:** (a) phase 10, as the plan says; (b) build `soil_wave` in phase 1,
  switched off, and turn it on as its own controlled change before phase 6
  depth claims; (c) on by default in v2.0.
- **Recommended:** (b) — costs little and keeps v2.0 comparable with v1.9.2.
- **Decide:** before phase 1 (that the function exists); the switch can wait.
- **Decided, 2026-12-13:** **on by default in v2.0** (owner). v2.0 is therefore not directly comparable with v1.9.2 on anything depth- or temperature-dependent; comparisons against the reference need a `soil_wave` off arm. Revisit D15 and D20 in that light.

### X10. Thermal function name: `activity` or `activity_rate`
- **Kind:** contradiction.
- **Documents:** 16 (`activity_rate(T)`), 07 and 08 (`thermal.activity_rate`),
  02, 03–06, 09–14 (`activity(T)`).
- **Recommended:** `activity` everywhere — one word in 16, 07 and 08. Spec 16
  was not edited in this pass, by instruction.
- **Decide:** before phase 1.
- **Decided, 2026-12-13:** `activity` everywhere (main session; a naming fix, not put to the owner).

### X11. Open sky is read as a sense but the plan has no such sense
- **Kind:** contradiction.
- **Documents:** plan §3.6 (`Senses`), 17, 18.
- **Evidence:** 17 and 18 both read "open sky"; plan §3.6 lists no light or sky
  sense. The earlier single upward ray reported open sky inside any vertical
  shaft and any chamber beneath one. Note 01: light changes *L. niger*
  orientation and route learning.
- **Options:** (a) add a light / open-sky environment read to `Senses`, defined
  as spec 18's share of the upper hemisphere clear for `SKY_HEIGHT`;
  (b) a material or region flag (what v1.x did, and what produced the
  `entranceY` trap).
- **Recommended:** (a).
- **Decide:** before phase 1.
- **Decided, 2026-12-13:** hemisphere open-sky sense (owner): an environment read of the share of the upper hemisphere clear for `SKY_HEIGHT`.

### X12. Put brood down by path length or by brood contact
- **Kind:** contradiction.
- **Documents:** 10, 19 (step 8; 19 now defers to 10, but the question stands).
- **Evidence:** type-specific carry distance (Sendova-Franks et al. 2004,
  [unverified] for the species) is what produces the measured ordering;
  note 04 proposes the classic touched-brood put-down (cohesion, no
  *L. niger* data); Lenoir 1981 [E, secondary] supports type discrimination.
- **Options:** (a) spec 10's path length, with arrestment for cohesion;
  (b) note 04's contact rule; (c) a minimum path length, then contact-weighted.
- **Recommended:** (a) as default; `drop_on_brood_contact` run in phase 3g.
- **Decide:** before phase 3.

### X13. Who owns worker lifespan
- **Kind:** contradiction.
- **Documents:** 03 (`EARLY_LIFE`/`LATE_LIFE`, "beyond lifespan"), 09 (a
  Gompertz hazard replaces lifespan).
- **Evidence:** note 05 recommends a hazard, not a fixed age.
- **Recommended:** 09 owns the hazard; 03 reads it.
- **Decide:** before phase 3.

### X14. Newborn stores
- **Kind:** contradiction — three documents, three answers.
- **Documents:** 05 (eclose empty; v1.x endowment only as the
  `eclosion_endowment` variant), 09 (counted source `ECLOSION_CROP` 0.70 /
  `ECLOSION_FAT` 0.25, swept including 0), 14 (stores come from larval feeding,
  though larvae receive no sugar).
- **Evidence:** v1.9.2 creates 0.95 units per eclosion from nothing
  (`:1014-1015`; the only caller is eclosion, `:1980`), about 1,800 units over a
  seasonal colony's life. No data on callow stores: FREE. Spec 05 estimates
  about 5% of a donorless founding cohort would starve before maturity if
  workers eclose empty (not run).
- **Options:** (a) eclose empty, fed by contact; (b) a counted, declared source;
  (c) a larval reserve passed on, which needs a new larval sugar rule.
- **Recommended:** spec 05 recommends (a) with (b) as control; spec 09
  recommends (b) with 0 as a swept arm; (c) only with evidence. **The 05 and
  09 defaults currently disagree (0 vs 0.70/0.25) and must be made one.**
- **Decide:** before phase 3.
- **Decided, 2026-12-22:** workers eclose empty and are fed by contact, option (a); the counted
  source of option (b) is the control. The queen founds in mid-July, so that the
  first workers meet honeydew (owner, with the review plan, Q3; with D47).
- **Applied:** not yet; step 3a (plan item 7a).

### X15. Home-mark persistence and saturation
- **Kind:** contradiction.
- **Documents:** 04, 18, 19.
- **Evidence:** homing by gradient needs a persistent, unsaturated home mark.
  04 carries `HOME_EVAP` 37 motion-s against `TRAIL_EVAP` 16.7 (a ratio near 2)
  and a cap (`HOME_MAX`) that may saturate the whole nest. Note 01: non-volatile,
  "much slower" than the ~47-minute trail; nest walls carry 4–5 times the
  arena's marking (71.0 / 15.6 / 17.1 ng walls / entrance / arena).
- **Options:** (a) a much longer home-mark lifetime, with the cap above any
  reachable equilibrium; (b) keep 04's values, accept no gradient inside and
  declare the ratio target met by construction.
- **Recommended:** (a), with the 4–5× ratio as the target.
- **Decide:** before phase 1 (the range the storage must hold); before phase 3 (the values).
- **Decided, 2026-12-22:** (a). The range is decided: 32-bit steps of 10^-6 per mm2, tested from a
  decay time of 37 to 28,200 motion-seconds, with the cap out of reach at 2,000
  per mm2 (X33; owner, with the review plan). The values of `HOME_EVAP`, `HOME_SAT` and `HOME_GAIN` are
  set together before phase 3.
- **Applied:** spec 04 steps 1a, 13, 15 and 22.

### X16. "Inside", the idle-ant trigger, and exit bookkeeping (03 vs 18)
- **Kind:** contradiction.
- **Documents:** 03, 18.
- **Evidence:** 18 now has a "between" region (passage, freshly dug gallery
  not yet marked). 03 sends state 0 to state 5 when "not inside", which would
  send idle ants already in the nest homeward. Three bookkeeping mismatches:
  a failed exit (18: trip budget, back to 0; 03: `OUTBOUND_MAX`, trip budget
  starting outside); state 5 inside (18: a carry time; 03: a path budget); an
  idle ant outside (18: stays in 0 under homing; 03: becomes state 5).
- **Options:** for the trigger, (a) "senses open sky" or (b) "not inside"; for
  bookkeeping, (a) 03's versions or (b) 18's.
- **Recommended:** trigger "senses open sky"; 03's bookkeeping (every walk
  timeout is a path budget, and state 5 has a budget and a lost counter).
- **Decide:** before phase 3.
- **Decided, 2026-12-22:** the trigger is "senses open sky", and every trip and return limit is keyed
  to it: under open sky the trip limit runs; anywhere else the outbound or the
  return path limit runs (owner, with the review plan). No state is left without a running limit.
- **Applied:** spec 03 (transition table, what the limits count), spec 18 steps 5
  and 11. The limits count path and are never reset, so that an ant going in and
  out of the mouth cannot restart them.

### X17. Navigating to a remembered place inside the nest (fetch)
- **Kind:** contradiction — and the reconciliation passes disagree on the fix.
- **Documents:** 06 (step 13: "retraces her own recent path"), 03 (state 8
  steers to a remembered cache), 18 (no in-nest memory; route memory is
  recorded only under open sky).
- **Evidence:** note 01: route learning is poor or absent in darkness; no path
  integration found for *L. niger*. Note 02: *C. fellah* chamber road-signs
  (other genus). In v1.9.2 fetch does fire: state 8 holds 0.9% and state 9
  0.1% of seasonal worker time.
- **Options:** (a) no place memory — fetch relies on marks and contact, or
  becomes a local search with a budget; (b) a short in-nest path memory,
  declared as an invention, FREE, with its own control; (c) task marks near
  caches; (d) remove fetch.
- **Recommended:** spec 18 recommends (a) with (b) as a named variant; spec 06
  recommends (b) as default, keeping fetch only if a `no_fetch` control shows
  benefit; spec 03 recommends (a) as local search, with (d) if its fire rate
  stays near zero.
- **Decide:** before phase 1. This is a sense the engine must provide or not.
- **Decided, 2026-12-13:** memory plus contact marks (owner, after research note 02's addendum on Heyman et al. 2019): a coarse remembered direction to a few known places sets the approach; non-volatile, task-specific surface marks read by contact at junctions decide entry; gravity for up and down. Declared as borrowed from *Camponotus*, with memory-off and marks-off controls.
- **Refined by X29 (owner, 2026-12-13):** remembered junction choices decide
  the branch when a trusted route exists; junction marks decide when memory is
  missing, weak, used up or broken. Note the difference from the evidence: in
  *C. fellah* marks strongly gate entry (about 5% entered unmarked corridors)
  even when memory sets the approach. The `junction_marks_off` and
  `place_memory_off` controls show which one the model's behaviour rests on.

### X18. Crop-to-fat conversion: lossless or lossy
- **Kind:** contradiction.
- **Documents:** 05 (lossless), 14 (`FAT_EFF`, remainder respired).
- **Recommended:** `FAT_EFF` as a swept parameter with default 1; 05's budget
  already carries the named loss term.
- **Decide:** before phase 3 (cheap to fix now; harmless to defer).

### X19. Who defines the nursing condition
- **Kind:** contradiction (minor).
- **Documents:** 19 (says 06 defines it), 06 and 03 (both now define it, the
  same way: state 0, inside, not carrying, and immature or
  `hp > NEST_BOUND_HP`).
- **Evidence:** note 02, source 3: starvation did not change *L. niger*
  aggregation, which argues against a crop-based condition.
- **Recommended:** 03 owns the definition; 06 and 19 point to it.
- **Decide:** before phase 3.

### X20. `lessons.md` row `no_global_brood_centroid` prescribes a climbed field
- **Kind:** contradiction.
- **Documents:** `lessons.md`, 10, 19; plan §4 table (now contact rules only).
- **Evidence:** the row says brood location is "a field ants climb, after
  research". Research notes 03 and 04 found none for this species.
- **Recommended:** reword to "no rule reads a position no individual could
  sense; the pile is held by contact rules". One pass put this before phase 1,
  two said it can wait; it is wording only.
- **Decide:** can wait.

### X21. Haul-spoil figures in the plan and lessons are out of date
- **Kind:** contradiction.
- **Documents:** plan §8, `lessons.md` (`haul_spoil_state_has_an_exit`), 03, 17.
- **Evidence:** those cite 23–35% from one late-run seed. The reference
  ensemble (12 seasonal seeds) measures 37.7% over the colony's life, 45.5%
  after the peak and 73.6% in the worst 100-day window. Measured in this pass
  from the same logs: post-peak state 6 is stuck haulers, not digging — see
  D31.
- **Recommended:** update the "must not reproduce" figures to the ensemble's.
- **Decide:** can wait.

### X22. Queen signal dynamics (11 vs 19)
- **Kind:** contradiction (minor).
- **Documents:** 11 ("any decay of the signal is a scheduled pass"), 19 (a
  readout with no dynamics, because nothing reads it in v2.0).
- **Recommended:** readout only; design dynamics when a reader is added.
- **Decide:** can wait.

### X23. `spec/README.md` asks for sense radii in cm
- **Kind:** contradiction.
- **Documents:** README ("Senses used … in cm"), its own units convention (mm),
  every revised document.
- **Recommended:** change the README to mm. Not edited in this pass, by
  instruction.
- **Decide:** can wait.

### X24. `parameters.toml` header still states the old basis
- **Kind:** contradiction.
- **Documents:** `parameters.toml` (px / 5 = cm, one cell = one voxel); README
  and every revised document (px × 0.5 = mm, one cell = 2.5 mm).
- **Evidence:** two registry literals are in old-basis cm:
  `LITERAL_queen_speed` 0.7 (now 1.75 mm per motion-s) and
  `LITERAL_queen_start_offset` 3.2 (now 8 mm).
- **Recommended:** handled by HANDOFF step 5 (convert the registry to mm, or
  add v2 units alongside); register the names in Appendix B at the same time.
- **Decide:** can wait (but before step 5 closes phase 0).

### X25. The 29-year queen record
- **Kind:** contradiction.
- **Documents:** 11; knowledge base (marks the record [E]); `formica.html:498-499`
  (calls it folklore).
- **Recommended:** research before correcting either; it changes no parameter.
- **Decide:** can wait.

### X26. Keeper report that warmth prevents dormancy
- **Kind:** contradiction.
- **Documents:** 12, 02; knowledge base §12 (colonies above 15 °C "do not
  properly enter diapause" [?]) against the endogenous sand-glass.
- **Recommended:** read Kipyatkov before treating it as unrecognised warm
  dormancy.
- **Decide:** can wait.

### Resolved during this pass
Recorded so they are not reopened: spec 03's brood-odour climb and spec 11's
queen gradient are replaced by spec 19's arrestment and random walk; spec 03's
H5 "path integration" is now spec 18's route memory; the forager mark now has
a home (04 owns storage and decay, 18 owns the rule); spec 05's lesson name is
now `queen_is_not_an_unbounded_sink`; leftover old-basis cm values in 02
(`SOIL_TAU`), 03 (`DIG_PATIENCE`) and 19 (`QUEEN_WALK_SPEED`,
`BROOD_ODOUR_R`) are converted. The founding cavity is 152 cells, not the 142
in `formica.html:351` and the v1.9 changelog (checked by running `buildWorld`).

---

## Open questions

### World and founding

#### D1. Founding cavity dimensions
- **Documents:** 01, 11; plan §3.1.
- **Evidence:** note 11 has no claustral-chamber measurement; it gives chamber
  thickness 4.4–7.6 mm, widths about 12 mm (*L. niger* mound) and 10–20 mm
  (*L. neoniger*), tunnels 1.7–3.7 mm and 0.04–0.06 cm³ per worker. The v1.x
  cavity read as lengths in 3D is about 19 cm³ — more than the whole 14 cm³
  nest of a 250-worker colony at day 88; read as volume, 2.4 cm³.
- **Options:** (a) chamber 16 × 6 mm (about 800 mm³) with a 4 mm shaft, about
  1.1 cm³ in all; (b) v1.x lengths in 3D; (c) v1.x cells as volume.
- **Recommended:** (a), FREE inside the measured ranges, swept against (c) at
  phase 3a.
- **Decide:** before phase 3.

#### D2. Arena layout and entrance
- **Documents:** 01, 15, 18.
- **Evidence:** none on *L. niger* entrance size: FREE. The far corner is
  1.81 m from the centre, 2.86 m from an edge midpoint; one trip covers about
  678 mm of path.
- **Options:** (a) arena centre, 10 mm hole; (b) edge midpoint, as v1.x;
  (c) centre, diameter swept 2.5–20 mm.
- **Recommended:** (c).
- **Decide:** before phase 1 (it fixes the world the engine builds).
- **Decided, 2026-12-13:** entrance at the arena centre, tunnel-sized: about 3 mm, swept 2–5 mm (owner, after research note 19); the sweep's lower end was raised to 2.5 mm by D55 so the shaft always passes the queen. Extra entrances may emerge if digging breaks through to the surface; they are kept and counted, not prevented.

#### D3. Queen body size
- **Documents:** 01, 11, 16.
- **Evidence:** knowledge base §2 gives 8–11 mm [?]; no research note gives her
  width. The founding shaft and chamber must pass her.
- **Options:** (a) a research note on queen length and width; (b) FREE
  `QUEEN_BODY_LEN` and `QUEEN_BODY_R`, with the cavity checked against them.
- **Recommended:** (a), then (b) as the fallback.
- **Decide:** before phase 1 (body clearance, D8).
- **Decided, 2026-12-13:** settled by research (owner chose research first): Seifert 1992 gives *L. niger* queen head width 1.62 mm, mesosoma length 3.01 mm, mesosoma height about 1.80 mm; mesosoma width about 1.9 mm is an estimate; gaster unmeasured (note 19). `QUEEN_BODY_R` about 1 mm plus a FREE gaster allowance.

#### D4. Soil depth: 1 m against the keepers' 2 m
- **Documents:** 01; plan §3.1.
- **Evidence:** note 11: young *L. niger* nests 14–19 cm; *L. neoniger* top
  0.3 m, shafts to 0.7 m; 2 m is [C] only.
- **Options:** (a) 1 m, with any dig that exposes the floor or sides reported;
  (b) 2 m; (c) per experiment.
- **Recommended:** (a).
- **Decide:** before phase 1 (world size); low risk.
- **Decided, 2026-12-13:** 1 m of soil, with any dig that reaches the floor or sides logged (owner).

### Units, geometry and contact

#### D5. Contact radius, and the v1.x rates that cannot carry over
- **Documents:** 16, 03, 04, 05, 06, 07, 08, 10, 11, 18, 19.
- **Question:** What is `CONTACT_R` — one value, body to body or centre to
  centre — and what happens to the rates tuned at v1.x reach?
- **Evidence:** every v1.x "contact" was 3–10 body lengths on the new basis:
  queen feeding 13 mm, trophallaxis block about 17 mm, state-5 arrival 17 mm,
  nurse pull 8 mm, hungry-larva reach 22 mm, brood search 19 mm. A 4 mm contact
  disc covers 0.03–0.15 of those areas, so `TROPH_RATE`, `QSOLICIT_GAIN`,
  `NURSE_RATE`, the 3.2/s nursing roll and `BROOD_SORT_RATE` lose 5–10× their
  partners at equal density. The queen-begging path — the only working protein
  trigger (D16) — loses most. Spec 06's earlier "1.0 cm" is 10 mm on the new
  basis (2.5 body lengths) and is withdrawn. Values FREE.
- **Options:** (a) one `CONTACT_R` near `BODY_LEN` (about 4 mm,
  centre to centre), every rate re-swept per contact against its own target;
  (b) body to body, about a 1 mm gap; (c) per-sense radii; (d) keep the rates
  and scale them by the inverse area ratio.
- **Recommended:** one value in spec 16 for every document — (a) or (b) — with
  rates re-derived, never copied. (d) assumes uniform density, which spec 19's
  arrestment is designed to break.
- **Decide:** before phase 1 (the definition); before phase 3 (the rates).
- **Decided, 2026-12-13:** one `CONTACT_R` of about 4 mm, centre to centre, for every document (owner); every v1.x rate re-swept per contact, never copied.

#### D6. Substrate reach for digging
- **Documents:** 07, 08, 16; plan §3.6 ("substrate within reach" has no
  radius).
- **Evidence:** `CONTACT_R` as mandible reach is generous; v1.x's use block read
  6–12 mm away. FREE.
- **Options:** (a) use `CONTACT_R`; (b) declare a separate substrate-reach
  radius in spec 16.
- **Recommended:** (b).
- **Decide:** before phase 1.
- **Decided, 2026-12-22:** closed. The reach is contact at the head, `CONTACT_GAP` beyond her head
  bead; no separate radius (owner, with the review plan). She digs, picks up and puts down with her
  mandibles, so option (b) would be a second number for the same place.
- **Applied:** spec 16 step 17; specs 07, 08, 17.

#### D7. Pellet volume against the time compression
- **Documents:** 07, 08, 17; plan §3.3, §3.8.
- **Evidence:** at 0.25 mm³ a nest is 160–320 pellets per worker and real ants
  dig 96–288 pellets per ant-day (notes 12 and 13, our arithmetic). A sim-day
  gives an ant 14 motion-seconds, about one 10 cm haul. v1.x carried about 62
  real pellets per trip. A 1.3 mm³ compact load is already 1.7 mm across (the
  narrowest tunnel); 13 mm³ is 3.7 mm (the widest).
- **Options:** (a) a load stands for many real pellets — a declared distortion;
  (b) digging and hauling run on their own clock; (c) more motion-seconds per
  sim-day for everyone.
- **Recommended:** (a), with the load removed as a thin layer within
  `DIG_FOOTPRINT_R`, so tunnel width is set by where ants dig, not by the load.
  This changes spec 17 step 1's "one pellet".
- **Decide:** before phase 1 — HANDOFF §6 marks it as needed before
  excavation is built, and it sets the edit size the voxel engine must serve.
- **Decided, 2026-12-13:** **more motion-time per sim-day** (owner), not a load that stands for many pellets. Consequence to carry into the plan: run time scales with the factor chosen, on top of the voxel study's hours-per-lifetime estimate, so the factor must be set against both the dig-rate evidence and the throughput budget.
  **Set, same day (owner): `DAY_SECONDS` = 3,000 motion-seconds per sim-day.**
  Arithmetic (not run): real *Lasius* groups dig 1–3 mm³ per ant-hour, 96–288
  pellets of 0.25 mm³ per ant-day; at about 10 motion-seconds per 10 cm haul
  that is 960–2,880 motion-seconds of hauling per average ant per day — 32–96%
  of a 3,000 s day (10–29% at 10,000; 1–3% in real time). Estimated run time
  for one 15-year lifetime, 5,000 workers, one thread, population-weighted,
  from the voxel study's throughput: 2–5 weeks at 3,000 (against 2–4 h at 14).
  With the study's two-phase threading (parallel sense-and-decide, serial
  apply in ant-id order; estimated 4–6× on 8 cores, phase-1 gate ≥ 4× and
  identical results at 1, 4 and 8 threads) one run is about 3–9 days. The
  serial apply phase (a few edits per tick at real dig rates, 0.1–0.3 ms each
  at 0.2 mm) may cap the gain; region-parallel edits in a fixed order are the
  remedy to test. Ensembles are bounded by total compute, not threads: a
  24-run matched experiment is about 5–12 weeks on 16 threads either way
  (estimate). Flagship runs get all threads; ensembles one thread per run.
  Treated as a convergence parameter: short real-time runs (`DAY_SECONDS`
  86,400) of founding and early digging check that 3,000 reproduces nest
  growth and behaviour; if not, step up. Loads are single real pellets; no
  pellet-equivalent distortion. Every motion-clock rate (trips, trail and mark
  decay, trophallaxis) now has 214× more motion time per sim-day than v1.x,
  so v1.x rates per sim-day cannot be carried over.
- **Run times restated, 2026-12-22.** The figures above assumed Rust to be 2.5 to 4 times
  as fast as Node; measured once, it is 1.6 to 2.25 times. The clock stays. A lifetime
  now stands at 8 to 13 days beside 15 others at a peak of 1,320 workers and 30 to 49
  days at 5,000 (plan §3.8, `spec/targets.md` 1.11). What a miss of the convergence
  runs changes is fixed in `spec/targets.md` section 4: the digging fixtures are judged
  at 86,400, and beyond a factor of 2 the question comes back to the owner.

#### D8. Body clearance in the fill safety test
- **Documents:** 08, 16; plan §9.
- **Evidence:** topology alone does not see a passage narrowed below body width:
  a fill can take a 2 mm tunnel to 0.5 mm with no topology change. `BODY_R` is
  unset; note 11 gives head widths of 0.5–1.0 mm.
- **Options:** (a) a ball check on the body-clearance space before and after
  the fill (`FILL_CHECK_R`); (b) topology only, clearance failures reported;
  (c) no fill where clearance after it would be under `2·BODY_R`.
- **Recommended:** (a), prototyped with spec 16's distance field, with a
  `fill_topology_only` control.
- **Decide:** before phase 1 (cost of the edit path).
- **Decided, 2026-12-13:** no body-clearance guard; ants dig through closures instead (owner, after research note 18; see X6).

#### D9. Brood item size and the settled-density threshold
- **Documents:** 10, 16, 09.
- **Evidence:** v1.x brood were points; in the volume they occupy surface.
  `BROOD_SETTLED` (4 others within 4.5 mm) may no longer make sense. FREE.
- **Options:** (a) declared per-stage radii, FREE; (b) points.
- **Recommended:** (a), with spec 16's open question 5.
- **Decide:** before phase 1 (what the engine stores per item).
- **Decided, 2026-12-13:** declared size per stage (owner); keeper-level defaults from note 19 (egg 0.5 mm, larva 1 → 4 mm with growth, cocoon about worker length), marked [C] and swept.

#### D10. `BROOD_SIGMA` scale in real units
- **Documents:** 10; plan §8.
- **Evidence:** on the 2.5 mm basis the larval carry is 14 mm (up to 23) and
  the v1.9.2 rings span about 100 mm — more than one real chamber (note 11:
  *L. neoniger* chambers 10–20 × 30–50 mm; *L. niger* 4.4–7.6 mm thick).
- **Options:** (a) keep the ratios, sweep the scale, claim the ordering and not
  the radii; (b) keep v1.x values; (c) set from Sendova-Franks distances once
  read.
- **Recommended:** (a).
- **Decide:** before phase 3.

#### D11. Width of the strip a passing ant marks
- **Documents:** 04, 16, 18.
- **Evidence:** fields are now surface densities; one pass's density depends
  on `MARK_STRIP_W`. Head width 1.08–1.15 mm (note 05). FREE.
- **Options:** (a) 2.5 mm, reproducing v1.x density per pass; (b) `2·BODY_R`,
  about 1 mm (2.5× denser against every threshold).
- **Recommended:** (a) as default, (b) swept; decided by the branch-accuracy
  target and `FIELD_RES` convergence.
- **Decide:** before phase 1 (field storage at `FIELD_RES`).
- **Decided, 2026-12-13:** default 2.5 mm with body width swept (main session; both arms are swept either way, so not put to the owner).

### Temperature

#### D12. Which temperature drives worker activity
- **Documents:** 02, 03, 05, 14, 16; plan §3.6.
- **Evidence:** in v1.9.2 every worker rate reads ambient (`therm()`,
  `formica.html:642-645`; `eager`, `:1144`); local temperature is read only by
  the dig/fill gate, brood and the queen. Plan §3.6 offers only local. In
  v2.0's field the arena is the warmest place; with the damped wave deep soil
  is warmer than the surface in winter. No study of worker thermal response
  specifically; Rathery et al. is [unverified].
- **Options:** (a) local, as spec 02; (b) ambient, as v1.9.2; (c) local, with
  the anchors shifted so mean annual activity stays near 0.62.
- **Recommended:** (a), with an `activity_input = ambient` control and (c)
  tested.
- **Decide:** before phase 3 — spec 02 asks for it before phase 1 because it
  fixes the thermal module's signature; the signature can take the input as an
  argument and defer the choice.

#### D13. What "one thermal curve" means
- **Documents:** 02, 07–15.
- **Evidence:** development is [E] (Kipyatkov); the chilling shape is [?] from
  *Pieris*; the `REMODEL_T` dig/fill stop is not supported by the Rathery
  mechanism (FREE).
- **Options:** (a) `activity` is the one rate curve; degree-days, `chill_rate`
  and `prey_phenology` are named, separately evidenced curves; every threshold
  is a declared gate with a gate-off control; (b) force everything through
  `activity`.
- **Recommended:** (a).
- **Decide:** before phase 3.

#### D14. The dig/fill temperature gate (`REMODEL_T`)
- **Documents:** 07, 08, 02.
- **Evidence:** v1.x's switch at 12 °C reads local temperature while the
  occupancy-memory gate reads ambient. Note 12 source 17 (*L. flavus*): the
  activation energy of digging matches walking; shape unchanged; no threshold.
  Lesson `winter_vacancy_is_not_abandonment`.
- **Options:** (a) a declared gate inside `thermal`; (b) the one curve only,
  with the winter lull left to emerge; (c) the curve for rates, with mark decay
  gated.
- **Recommended:** (b), tested against the winter-vacancy lesson; fall back to
  (a) if it fails.
- **Decide:** before phase 3.

#### D15. `SURF_WARM` and `SOIL_TAU` in real units
- **Documents:** 02, 01, 10.
- **Evidence:** a 6 °C excess decaying over 35 mm is a calibration, not soil
  physics (note 15: in the conduction solution the mean is the same at every
  depth). Below about 70 mm the nest is colder than ambient all year — most of
  a real-sized nest.
- **Options:** (a) keep for comparability; (b) drop it when `soil_wave` comes
  in; (c) re-derive from a measured surface-to-soil offset.
- **Recommended:** (a) in v2.0, revisited with (b).
- **Decide:** can wait.

### Dormancy and diapause

#### D16. Does larval contact mobilise foragers in v1.9.2?
- **Documents:** 03, 05, 06, 11; `CLAUDE.md` and the Field Manual ("larval
  hunger propagates nurse by nurse").
- **Evidence (arithmetic from the file, not run):** a larval contact event
  adds `PDRIVE_GAIN·dt` ≈ 0.0058 at most 3.2 times a second (`:1098`, `:1112`):
  at most 0.019 per motion-second. Decay is a constant 1.1 per sim-day, 0.079
  per motion-second, at every temperature (`:2070`). Only the queen's begging
  (`QSOLICIT_GAIN`, `:1089`) reaches `PDRIVE_TRIGGER`. The larval route also
  raises the drive only when no cache lies within 260 px. Main session
  re-checked every line and the arithmetic.
- **Options:** (a) confirm with a matched v1.9.2 arm with `QSOLICIT_GAIN = 0`
  set by the harness `transform` — confirmed if protein departures fall to
  zero; (b) a headless run logging `pd` increments by source; (c) assume it.
- **Recommended:** (a), in the reference ensemble, before spec 06's rule is
  tuned — one cheap run against a headline claim. If confirmed, correct
  `CLAUDE.md` and the Field Manual.
- **Decide:** before phase 3.
- **Answered, 2026-12-22:** no. With `QSOLICIT_GAIN` = 0 v1.9.2 made 0 protein
  trips in 700 days in all 3 seeds, against 804 to 944 with begging on
  (`docs/review-2026-12-22/evidence/scripts/D-qsol.mjs`). `CLAUDE.md`, the page,
  `README.md` and the Field Manual were corrected the same day.

#### D17. `PDRIVE_GAIN` reachability in v2
- **Documents:** 06, 03.
- **Options:** (a) sweep subject to gain × contact-event rate > decay per
  motion-second; (b) proportional (exponential) decay instead of linear;
  (c) drop the larval channel and keep only queen begging.
- **Recommended:** (a), with spec 06's fire counter as acceptance.
- **Decide:** before phase 3, together with D52 (the decay rate is one of the rates D52 moves).

#### D18. The warm arm's definition
- **Documents:** 02, 12, 11, 14, 15; plan §8 and phase 5.
- **Evidence:**
  - At a constant 22 °C v1.9.2 never becomes a colony: 12 reference seeds made
    13–15 workers; on the workstation, 4 seeds each at `CHILL_WARM_FLOOR` 0.03
    and 0.10 made 13–16. The floor changed only how long the lone queen stays
    dormant (time-weighted share 0.88 vs 0.74; last worker or brood alive near
    day 1470 vs 690).
  - `termRate(22)` = 0.041, so floor 0.03 never binds at 22 °C. Predicted steady
    dormant shares are 0.87 / 0.74 / 0.53 for floors 0.03 / 0.10 / 0.25
    (arithmetic); the measured two match. Dormancy lasts about 1349 / 550 / 220
    days, so only 0.25 is shorter than `GLASS_LEN`. Floor 0.25 — where v1.6's
    three-year sweep had warm beating seasonal — has never been run over a
    lifetime.
  - The v1.9.2 warm arm also holds **food** constant (`warmth` 0.75, about 7
    patches all year), so the pair differs in temperature and food at once.
  - The workerless-queen state is not confined to the warm arm (X1).
  - Knowledge base §12 gives 20–22 °C as a founding temperature [C].
- **Options:** (a) constant 22 °C from founding, reported as a founding result;
  (b) seasonal through founding and the first winter, then constant warmth
  from a recorded event such as the first reactivation; (c) the seasonal curve
  with a raised winter minimum; (d) run floor 0.25 over a lifetime before
  choosing.
- **Recommended:** (d), then (b) for the owed lifetime pair, with (a) kept as
  its own result; the food calendar held seasonal in every arm so the arms
  differ only in temperature.
- **Decide:** before phase 3 (targets are fixed before any v2 output).

#### D19. `Q_GLASS0` and first-year larval diapause
- **Documents:** 12, 13, 11.
- **Evidence:** the glass now runs during founding. The first-season larval
  halt falls on day 148.2 − `Q_GLASS0` (clocks are inherited copies). At 80 the
  halt is day 68: the founding cohort (pupated by about day 54 at 20 °C)
  escapes and later year-1 brood overwinters. At 0 it is day 148; at about 143
  the founding cohort halts on day 5. Eidmann 1926 [E]: field queens often
  overwinter before laying; knowledge base §13 [C]: the first diapause may be
  skipped. No evidence on first-year larval diapause.
- **Options:** (a) 80; (b) 0; (c) about 143, the natal colony's phase; (d) 150
  with a founding pause, which needs a `queen.phase` exemption v2 does not port.
- **Recommended:** (a) as default, swept 0–150 against target 3a at 20 and
  24 °C, with zero founding larvae halted.
- **Decide:** before phase 3.

#### D20. Ambient or chamber temperature for chilling and the wake trigger
- **Documents:** 02, 12, 13.
- **Evidence:** v1.8's chamber chilling failed (brood held about 4 °C above
  ambient; a cohort took two winters). Note 15: amplitude 0.58–0.64 of the
  surface at 1 m, lag 26–31 days; a deep chamber near the 16 °C mean would take
  about 407 days to chill (arithmetic); with the wave, the 1 m winter minimum
  is about 10 °C and `chill_rate` about 0.43 against 0.82 at 7 °C. Note 14: no
  *L. niger* overwintering depth is known.
- **Options:** (a) ambient (`T_season`), as v1.x — the only variant that has
  passed a run; (b) local at the queen or larva; (c) soil temperature at her
  depth, without the brood-care excess, once `soil_wave` exists.
- **Recommended:** (a) for v2.0; re-decide with (c) when the damped wave is
  switched on, using spec 13's measured brood chill sums.
- **Decide:** before phase 3 for (a); the rest can wait.

#### D21. What stops winter foraging (`DORMANT_T`)
- **Documents:** 02, 03, 05, 14.
- **Evidence:** `DORMANT_T` is declared (`:484`) and read nowhere; the "no
  leaving below 10 °C" gate in the changelog and Field Manual does not exist.
  Fat is drawn into the crop only at crop ≤ 0.02 (`:2066-2068`), so a fat-fed
  ant sits below `EXIT_CROP` all winter with the sugar trigger near maximum.
  Replacing `eager` with `activity` makes winter departures about four times
  likelier. Under v2.0's analytic field and the v1.x season the arena never
  falls below 13 °C, so 10 °C never fires outside; at the 7 °C minimum it fires
  only more than about 16 mm below the soil top. One v1.9.2 seed had 57–73% of
  workers in states 2–5 in winter. No source gives a no-foraging temperature.
- **Options:** (a) spec 14's cold turn-back with `cold_memory` (now carried in
  03); (b) a plain gate on the leaving triggers; (c) delete `DORMANT_T` and
  accept the `THERM_LO` floor; (d) the sugar trigger reads crop plus fat;
  (e) a worker clock.
- **Recommended:** (a), with `DORMANT_T` restated for local temperature and set
  against the phase-3c cold-season occupancy target, plus a no-turn-back
  control.
- **Decide:** before phase 3.

#### D22. Thermal or endogenous induction of larval diapause
- **Documents:** 13, 12.
- **Evidence:** knowledge base §6 [E]: low temperature induces larval diapause
  (Kipyatkov & Lopatina 2004); maternal induction [C]. v1.8 rejected a thermal
  gate for a model reason (the threshold is crossed twice a year).
- **Options:** (a) the inherited clock (current); (b) thermal; (c) the clock
  modified by temperature.
- **Recommended:** (a) until the paper is read.
- **Decide:** can wait.

#### D23. `LARVA_WINTER_DRAIN` scaling
- **Documents:** 13, 14.
- **Evidence:** FREE; mean worker fat sits at its cap in 45% of seasonal
  reference samples, a suspected sign the starvation mechanism is idle.
- **Options:** (a) activity-scaled, re-anchored at activity 1, swept
  0.001–0.01; (b) flat, as v1.x.
- **Recommended:** (a).
- **Decide:** before phase 3.

#### D24. Do diapausing larvae beg or get fed?
- **Documents:** 13, 06.
- **Evidence:** v1.9.2 feeds halted larvae and counts them as stalled, which
  contaminates the 18.3% stalled-larva readout (`:675`). None found.
- **Options:** (a) no begging or feeding while halted, excluded from the
  stalled readout; (b) fed, as v1.x.
- **Recommended:** (a).
- **Decide:** can wait.

### Queen

#### D25. Deterministic queen lifespan
- **Documents:** 11, 14; plan §8.
- **Evidence:** the queen dies on day 5881 in every seasonal seed — metabolic
  age depends only on the temperature curve (mean `thermNow` 0.578, 16.1 years,
  against the source comment's "about 15 years at 0.62×"). Knowledge base §4:
  10–15 years [E]. Note 05 recommends a hazard over a fixed lifespan, for
  workers; nothing for queens.
- **Options:** (a) keep one number and declare no variance; (b) draw it per
  queen with a FREE spread, as workers' 0.7–1.3; (c) a Gompertz-type hazard on
  metabolic age; (d) rely on emergent spread from local-temperature ageing in
  3D.
- **Recommended:** (b).
- **Decide:** can wait (before phase 5).

#### D26. One currency for queen and worker stores
- **Documents:** 11, 14, 05, 09.
- **Evidence:** queen fat (`Q_FAT0` = 1) and worker crop and fat are on
  different scales; v1.x never converts. FREE.
- **Options:** (a) 1 queen-fat unit = 4 crop units, implied by `Q_EGG_FAT`
  0.0125 against `EGG_CROP` 0.05 (makes `Q_BASAL` 0.024 crop per sim-day, 1.33×
  a worker's `METAB`); (b) a real unit for every store (mg of sugar
  equivalent); (c) separate scales with a declared efficiency.
- **Recommended:** (a) for v2.0.
- **Decide:** before phase 3.
- **Decided, 2026-12-22:** (a): 1 queen-fat unit = 4 crop units, one budget for all (owner, with the review plan, Q4; with
  X1). Founding cannot be built without it.
- **Applied:** not yet; step 3a (plan item 7a).

#### D27. The queen's reach (`Q_REACH`)
- **Documents:** 11, 16, 19.
- **Evidence:** queen 8–11 mm [?]. The earlier 2 cm proposal was an artefact of
  the 1 cm cell; v1.x cue radii of 35–85 mm are not contact on any basis.
- **Options:** (a) 8 mm, about her body length; (b) `CONTACT_R`; (c) swept
  4–12 mm.
- **Recommended:** (a), with (c).
- **Decide:** before phase 3.
- **Decided, 2026-12-13:** closed by X27 (owner): the queen's reach is her body outline plus `CONTACT_GAP`; `Q_REACH` is retired.

#### D28. Can the queen be fed through contact alone?
- **Documents:** 19, 05, 11.
- **Evidence:** at equal density a contact disc gives about a tenth of v1.x's
  13 mm feeding reach. Note 03: no *L. niger* retinue or attraction study.
- **Options:** (a) spec 19's arrestment alone; (b) a stronger queen term in the
  leave rate; (c) a retinue behaviour with evidence; never a wider radius.
- **Recommended:** (a), measured in phases 3b and 3g, with (b) as the first
  remedy.
- **Decide:** before phase 3.

#### D29. Conservation leaks in egg handling
- **Documents:** 11, 09.
- **Evidence (verified in the file):** a late egg refunds 0.02 (`:1888`)
  against `EGG_CROP` 0.05 (`:419`); a full brood table drops a paid-for egg
  (`addBrood` returns −1 at `:1034` after fat or crop and sperm were taken at
  `:1724` or `:1829`).
- **Options:** (a) refund equals content or a named digestion loss; the egg is
  paid only in the action that creates it, and a failed creation ends the run;
  (b) leave both as declared losses.
- **Recommended:** (a).
- **Decide:** before phase 3.

### Nutrition

#### D30. Trophallaxis partner choice
- **Documents:** 05, 03.
- **Evidence:** v1.9.2 reads every crop in an 18 mm block and picks the
  emptiest. Greenwald et al. ([unverified]) covers volume and departure, not
  choice. FREE.
- **Options:** (a) uniform among idle contacts, crops known only during the
  bout; (b) the emptiest among contacts; (c) the v1.x block.
- **Recommended:** (a) default, (b) as `pick_emptiest`, (c) only as a non-local
  reference. At contact range (a) and (b) should barely differ.
- **Decide:** before phase 3.

### Excavation and filling

#### D31. Is v1.9.2's post-peak hauling continued digging or stuck haulers? — answered
- **Documents:** 07, 08, 03.
- **Answer (measured in this pass from `experiments/reference-v192/lifetime`,
  12 seasonal seeds, 100-day windows with at least 20 workers):** each dig is
  exactly one entry to state 6 (`:1232` counts it, `:1234` sets the state), so
  state-6 worker-days per dig is the mean time one pellet is carried.
  - Before the peak: a median of 15.7 sim-days per pellet; 0.010 digs per
    worker-day; 0.28 fills per dig.
  - After the peak: a median of 259 sim-days per pellet (214–309, every seed);
    0.002 digs per worker-day; 1.45 fills per dig.
- **Reading:** post-peak state 6 is stuck haulers, not digging. The colony
  backfills on balance after the peak, but slowly; the nest stays large per
  ant because about 45% of the workforce carries one pellet for most of its
  life while fill is tried only from state 0. Even before the peak a 16-day
  haul is far beyond any plausible trip. The v2 haul exit (spec 17) and the
  `haul_spoil_state_has_an_exit` lesson carry this; no decision remains.

#### D32. Where fill material comes from, and whether the nest can shrink
- **Documents:** 08, 07, 17; plan §8; `lessons.md`.
- **Evidence:** relocating soil inside the nest is volume-neutral, so a nest can
  shrink only by soil from outside, loose soil already inside, or collapse.
  Note 13: fill uses pellets in transit; *Acromyrmex* refills with removed
  pellets [sec]. Note 07: *L. niger* puts refuse outside and tolerates unused
  chambers — undercutting the changelog's "middens inside" explanation of
  churn. *L. niger* refilling is [E] (García Ibarra 2024).
- **Options:** (a) only loose spoil already inside, plus haulers placing loads
  at fill sites — the nest stops growing but cannot shrink much; (b) workers
  fetch surface spoil back in (`fill_fetches_spoil`); (c) collapse of unused
  galleries; (d) the target becomes "no growth while the colony shrinks" (X3).
- **Recommended:** (a) as the rule, (b) as a variant, (d) for the targets.
- **Decide:** before phase 3.

#### D33. Crowding unit and the carried dig/fill thresholds
- **Documents:** 07, 08, 16 (step 17).
- **Evidence:** v1.x thresholds are per area of cross-section, soil included;
  v2 is per mm² of surface. Carried over, the fill onset sits at 0.68 cm³ per
  worker, 8–17× the measured void. Note 12: the crowding cue is unknown for
  *Lasius*; fire ants use collision rate (note 17).
- **Options:** (a) carry 0.068 and 0.0037 ants/mm² and sweep; (b) re-derive from
  measured void per worker; (c) density per mm³.
- **Recommended:** (a), swept together with `CELL_COMMIT`, with no tuning to the
  slab.
- **Decide:** before phase 3.

#### D34. Fast or slow dig trigger
- **Documents:** 07, 16 (step 18).
- **Evidence:** v1.x code uses the slow mark while its comments say fast. Note
  12 proposes contact rate; note 13 stop by dilution; lesson
  `dig_and_fill_cannot_chase_each_other`.
- **Options:** (a) slow trigger; (b) fast (her own contact rate); (c) both.
- **Recommended:** (a), with the fast sense used only for turning back unladen;
  judged by the add-workers test and the slab's shape transition.
- **Decide:** before phase 3.
- **Decided, 2026-12-22:** (b), against the recommendation above: how crowded **she** has been in the
  last hour makes an ant dig; the slow mark is kept for filling only (owner, with the review plan, Q6).
  A mark that averages 15 days cannot start digging before day 4.4, and the
  targets want hours (review finding A9).
- **Applied:** not yet; step 3e (plan item 7e).

#### D35. Dig age and the fill product
- **Documents:** 08, 17.
- **Evidence:** note 17: the only time-stamp analogue is a building pheromone
  lasting 800–1,200 s; note 13: unknown whether refilled soil is
  distinguishable.
- **Options:** dig age as (a) a digger's mark decaying over `CELL_COMMIT` or
  (b) a time-stamp field; the fill product as loose spoil (can fall from a
  ceiling) or consolidated soil.
- **Recommended:** (a); fill consolidated and diggable at `SPOIL_DIG_RATE`.
- **Decide:** before phase 1 (what is stored); before phase 3 (what an ant reads).
- **Decided, 2026-12-22:** fill is a solid material of its own, and the day a surface was exposed is
  stored (owner, with the review plan, Q5). Whether an ant reads an age or a mark that fades stays open.
- **Applied:** spec 01 step 8; spec 08.

### Brood

#### D36. Pile cohesion without a centroid
- **Documents:** 10, 19, 03, 11.
- **Evidence:** note 04: no *L. niger* orientation to brood beyond contact;
  brood pheromones contested. Nurse clusters are stable by a low leaving
  probability [E] (note 02).
- **Options:** (a) arrestment plus isolation-biased pickup only;
  (b) `BROOD_ODOUR_R` > 0, spec 19's variant; (c) a known pile, as a control
  only.
- **Recommended:** (a), decided by the phase-3g controls (`no_isolation_bias`,
  uniform leaving, known pile).
- **Decide:** before phase 3.

#### D37. Which brood-ring statistic is the target
- **Documents:** 10; plan §8; `targets.md`.
- **Evidence:** the reference measures distance to the unweighted mean of all
  live brood, every 5 sim-days with at least 12 items, in 100-day windows with
  at least 50 of each stage: egg 33.0 < pupa 54.4 < larva 100.1 px, ordered in
  216 of 231 windows (12 seeds). The published 34.8 / 65.9 / 70.3 used an
  unrecorded method and is not comparable number for number.
- **Options:** (a) v2 reports the centroid statistic and a medoid / pairwise
  ordering, and the slab is compared on the centroid statistic; (b) medoid
  only.
- **Recommended:** (a).
- **Decide:** before phase 3.

#### D38. What happens to males
- **Documents:** 09, 11; plan §3.5.
- **Evidence:** v1.9.2 lays males only after 14,000 fertilised eggs; reference
  lifetimes lay about 4,700, so no reference run produced a male (inferred; no
  male counter). Worker-produced males [E] are not modelled.
- **Options:** (a) removed at emergence through a named, counted sink;
  (b) kept as consuming non-working adults.
- **Recommended:** (a), with a male test fixture so the path is exercised.
- **Decide:** can wait.

#### D39. Adult size and lifespan from the larval record
- **Documents:** 09, 03; `targets.md`.
- **Evidence:** note 05: Kramer et al. 2016 (early cohort 434 ± 44 d against
  309 ± 36 d; "early" means callows from about 8-month colonies of 18 ± 8
  workers, **not** founding nanitics; the smaller cohort lived longer and the
  authors doubt size is causal); Gutiérrez et al. 2020 (feeding frequency and
  P:C set head width). No feeding-to-lifespan experiment; comparative data run
  the other way.
- **Options:** (a) size from feeding rate [E direction], hazard through a FREE
  mapping with default sign matching Kramer, swept through zero and the
  opposite sign; (b) hazard from size; (c) one hazard curve for all workers.
- **Recommended:** (a).
- **Decide:** before phase 3.

### Signals and orientation

#### D40. Day and night
- **Documents:** 18.
- **Evidence:** v2.0 has permanent daylight outside; light changes route
  learning and trail laying (note 01).
- **Options:** (a) later, as a separately controlled change; (b) now.
- **Recommended:** (a).
- **Decide:** can wait.

#### D41. Exit from a dark nest is a design choice
- **Documents:** 18, 03, 17.
- **Evidence:** note 02: no literature answer for how an ant finds the exit of
  a dark nest. *L. niger* senses gravity but its tunnels show no gravity
  orientation [?] (notes 16, 02). No trail polarity is known (note 01).
- **Options:** (a) spec 18 steps 1–3 (trail read with home-mark polarity, then
  forager mark, then wandering); (b) add memory of the way in; (c) "go up" by
  gravity. Each judged against the *known entrance* and *no forager mark*
  controls.
- **Recommended:** (a), decided in phase 3c by metrics pre-registered in
  `targets.md` (share of outbound ants not out after `OUTBOUND_MAX`, median exit
  path by temperature band, intake per worker, cold-season occupancy at the
  mouth).
- **Decide:** before phase 3.

#### D42. Which clock trail evaporation runs on
- **Documents:** 04, 18; plan §3.8.
- **Evidence:** a real trail lasts about 47 minutes (note 01; Beckers et al.
  1993, abstract) — about 2,800 motion-seconds on the motion clock (170× v1.x)
  or about 0.46 on the development clock (36× shorter). v1.x's 16.7 s is
  justified only as outlasting a round trip. Spec 18 writes forager-mark decay
  per sim-day.
- **Options:** (a) motion clock; (b) development clock; (c) FREE, fitted to the
  70% branch-accuracy target.
- **Recommended:** (c) until the time compression (D7) is decided, with all
  three marks on one clock.
- **Decide:** before phase 1 (the range the storage must hold); before phase 3 (the value).
- **Decided, 2026-12-22:** the motion clock. `TRAIL_EVAP` is 2,820 motion-seconds, the measured 47
  minutes, with 98 as the second arm (owner, with the review plan, Q9).
- **Applied:** spec 04 step 15.

#### D43. Does a resting ant mark?
- **Documents:** 04, 18, 19.
- **Evidence:** deposit per mm walked means a still cluster marks nothing, yet
  note 02 attributes nest-wall marking to body contact. Rate FREE.
- **Options:** (a) per mm only; (b) per mm plus a rate while standing.
- **Recommended:** (a), switching to (b) if the 4–5× wall-to-arena ratio is
  not reached.
- **Decide:** can wait.

#### D44. `TRAIL_BOOST_RANGE` on the 2.5 mm basis
- **Documents:** 04.
- **Evidence:** 34 px is now 17 mm, about four body lengths; the evidence is
  up to 22× more pheromone "within 10 cm of the food", and by 100 mm the v1.x
  boost has fallen to 1.06.
- **Options:** (a) 17 mm; (b) about 50 mm; (c) about 100 mm.
- **Recommended:** sweep 17–100 mm, without defending the v1.x value.
- **Decide:** before phase 3.

### Environment and food

#### D45. Food on a calendar or on degree-days, and rescaled years
- **Documents:** 15, 02, 12.
- **Evidence:** note 06: aphid colonies crash in midsummer while it is warmest
  [E]; how food follows a rescaled year is "a declared modelling decision, not
  a literature result". Prey may follow accumulated heat [sec].
- **Options:** (a) aphids on a fraction of the thermal year; (b) accumulated
  degree-days; (c) instantaneous temperature (v1.x, kept as a control).
- **Recommended:** (a) for aphids and degree-days for prey, so a rescaled year
  rescales food and temperature together.
- **Decide:** before phase 3.

#### D46. Environment scaling with arena area
- **Documents:** 15, 01, 03.
- **Evidence:** the v2 arena is 6.55 m², 84× v1.x's; one trip covers about
  678 mm. v1.x densities read as real units give 250–675 standing patches over
  the arena. v1.9.1: more ground halved the day-300 population. No sourced
  density (note 06: FREE).
- **Options:** (a) v1.x density over the whole arena; (b) v1.x counts on a full
  ring 117.5–165 mm around the central entrance; (c) a sourced density.
- **Recommended:** (b), with the open field as a configuration and the
  population change reported, not tuned away.
- **Decide:** before phase 3.
- **Decided, 2026-12-22:** the food supply is taken at its upper default, `APHID_DENSITY` 190 per m2,
  and the colony reaches whatever size that feeds, up to about 1,300 workers. One
  flagship run at 5,000 workers gets more food (owner, with the review plan, Q1).
- **Applied:** the budget and the targets, plan item 4.2; spec 15, plan item 7c.

#### D47. The founding colony and the aphid calendar
- **Documents:** 15, 11, 12, 02.
- **Evidence:** founding (sim-day 0) falls after the last aphid establishment
  and the aphid season ends around day 80, so the first workers may meet no
  honeydew until the next spring. `SEASON.PEAK` and the calendar mapping are
  FREE.
- **Options:** (a) accept it and measure at 3a; (b) shift `PEAK` or the
  mapping; (c) seed patches regardless.
- **Recommended:** (a).
- **Decide:** before phase 3.
- **Decided, 2026-12-22:** the queen founds in mid-July, 0.05 of a year before the summer peak
  instead of 0.07 after it (owner, with the review plan, Q3; with X14). In a small calculation first-year
  worker survival goes from 12% to 81%; it is inside the published flight season.
- **Applied:** not yet; step 3a (plan item 7a).

#### D48. `FOOD_SENSE_R` beyond contact
- **Documents:** 15, 03.
- **Evidence:** v1.x's 20 px patch radius is 10 mm (2.5 body lengths), prey
  5.5 mm; in v1.x these double as item size. FREE.
- **Options:** (a) justify as a sense; (b) shrink to the item's real extent,
  with contact detection.
- **Recommended:** (b), with reach-matched density revisited afterwards.
- **Answered, 2026-12-22, by X27:** (b). X27 already gives food items the one
  contact rule; the 10 and 5.5 mm are the items' own extents. `FOOD_SENSE_R` is
  removed.

#### D49. Thermal anchors and prey arrival process
- **Documents:** 02, 15.
- **Note:** `THERM_ZERO` / `THERM_REF` anchors, and Poisson against renewal prey
  arrival, are open questions inside those documents; both can wait.
- **Decide:** before phase 3.

## Raised while applying the decisions (2026-12-13)

Found by the five passes that wrote the decisions into the specs and plan.
None is decided.

### X27. Contact for bodies much larger than a worker, and for extended items
- **Kind:** contradiction.
- **Documents:** 16 (step 17), 05, 11, 19; D5.
- **Question:** D5 fixed one `CONTACT_R` of 4 mm, centre to centre. That fits
  two workers (about 4 mm long). It does not fit the queen (8–11 mm long [?]):
  a worker touching her gaster can be outside 4 mm of her centre. Nor does it
  fit food sources with an extent (aphid patch about 10 mm), where spec 05
  measures from the item's extent. `Q_REACH` (8 mm, spec 11) is a second
  radius for the queen.
- **Options:** (a) contact is a gap between body surfaces (capsules), with one
  value chosen so worker–worker contact stays about 4 mm centre to centre;
  (b) centre to centre for workers and brood, surface distance for the queen
  and extended items; (c) one 4 mm centre-to-centre rule everywhere and accept
  the queen effect.
- **Recommended:** (a) — one rule that reduces to D5 for workers.
- **Decide:** before phase 1 (the engine's contact query).
- **Decided, 2026-12-13:** gap between body outlines (owner): contact when the gap is at most `CONTACT_GAP`, default 1 mm, FREE, swept 0–2 mm; one rule for workers, the queen, brood and food items; for two workers it reproduces D5's ~4 mm. `Q_REACH` retired (closes D27). Spec 16 owns the geometry.
- **Added, 2026-12-22, step 5.5:** no contact through ground (spec 16 step 17). The
  walls between galleries can be 1 mm thick, which is the gap itself.

### X28. The rock cap forbids the extra entrances D2 allows
- **Kind:** contradiction.
- **Documents:** 01 (step 5a, open question 7), 07, 15; D2.
- **Evidence:** the rock cap carried from v1.9 covers the whole arena except the
  entrance seam and is never dug, so no extra entrance can form in the default
  world. The cap was a v1.x device to keep the seam the only way in, not
  biology; *L. neoniger* colonies add entrances as they forage (note 19).
- **Options:** (a) remove the cap (soil to the surface), so entrances can open
  anywhere; (b) a diggable cap (a harder surface crust); (c) keep the cap and
  drop the "extra entrances may emerge" part of D2.
- **Recommended:** (a) or (b); (c) undoes an owner decision.
- **Decide:** before phase 1 (world geometry).
- **Decided, 2026-12-13:** remove the cap (owner): soil runs to the surface everywhere; the default world has no rock; entrances can open wherever digging breaks through. Spec 01 owns the geometry.

### X29. Place memory is a direction the engine computes
- **Kind:** contradiction (principle).
- **Documents:** 18 (cue E), 03, 06; proposed lesson
  `no_ant_knows_a_coordinate`.
- **Evidence:** X17's place memory gives the ant a coarse sector toward a
  remembered place, which the engine computes from stored positions. The
  *C. fellah* study shows ants remember several places but not how (note 02);
  path integration fits only 52% of its returns.
- **Options:** (a) accept it as a declared engine-supplied sense, with the
  `place_memory_off` control, and word the lesson to allow it; (b) derive the
  direction from something the ant could hold herself (e.g. a remembered
  sequence of turns at junctions — "motor learning", one of the study's
  candidates).
- **Recommended:** (a) for v2.0, with (b) as a later variant.
- **Decide:** before phase 1 (it is a sense the engine provides).
- **Decided, 2026-12-13:** remembered junction choices (owner, after research note 02's second addendum): for a few places she remembers the choices she made at junctions on her last successful trip and repeats them, with a recall error per junction; junction marks decide when memory is missing or weak; gravity for up/down. Nothing computes a direction from positions, so `no_ant_knows_a_coordinate` holds. Capacity small, FREE, swept down to zero (*L. niger* learns poorly in darkness). Spec 18 owns the rule; the sector version is retired.

### X30. `lessons.md` rows that contradict the decisions
- **Kind:** contradiction.
- **Documents:** `lessons.md` (`fill_never_breaks_connectivity`,
  `no_global_brood_centroid`); X6, D8, X20.
- **Recommended:** reword when `lessons.md` is next edited (with the Appendix A
  names). Not edited in this pass.
- **Decide:** can wait.

### D51. Can ants tell fill from undisturbed soil?
- **Documents:** 07 (obstruction digging, open question 11), 08, 17; D35.
- **Question:** obstruction digging assumes a blocked ant can tell loose spoil
  or fill from undisturbed soil by contact. If fill is consolidated and
  indistinguishable (D35 is open), filled passages are never dug through.
- **Options:** (a) fill stays loose spoil until re-consolidated over a FREE
  time; (b) a digger's mark on fill (D35 option a) marks it as recent;
  (c) an obstructed ant digs any soil.
- **Recommended:** decide with D35; (b) reuses its mechanism.
- **Decide:** before phase 1 (what is stored); before phase 3 (what an ant reads).
- **Decided, 2026-12-22:** the world stores fill as its own material (owner, with the review plan, Q5; with D35), so the
  question can be asked. Whether an ant feels the difference stays open.
- **Applied:** spec 01 step 8; spec 07.

### D52. Behavioural rates written per sim-day under the new clock
- **Documents:** 06 (`PDRIVE_DECAY`), 11 (`Q_SOLICIT_DECAY`), 07
  (`DIG_REFRACT`), 14 (`COLD_MEMORY_DECAY`), 03 (trip-start rates); D7.
- **Evidence:** at 3,000 motion-seconds per sim-day, a decay of 1.1 per sim-day
  is 0.00037 per motion-second (0.079 at 14); `DIG_REFRACT` carried in
  sim-days would cap a digger at about 1.8 digs per sim-day against 96–288
  measured; one beg would stay readable for about 2,100 motion-seconds.
- **Question:** which behavioural rates move to the motion clock, and from what
  evidence are they re-derived?
- **Recommended:** every behaviour rate on the motion clock; physiology stays
  per sim-day (spec 14's split). Re-derive each against its owner's target.
- **Decide:** before phase 3.

### D53. Open sky: hemisphere about world up or about the surface normal?
- **Documents:** 18 (cue D), 16 (step 20); X11.
- **Options:** (a) world up (gravity), so an ant on a wall under an overhang
  reads covered; (b) her surface normal.
- **Recommended:** (a) — "sky" is above, and gravity is already a sense.
- **Decide:** before phase 1.
- **Decided, 2026-12-13:** world up, by gravity (owner).

### D54. Brood thresholds with sized items
- **Documents:** 10 (`BROOD_SETTLED`, 3D notes), 16; D9.
- **Question:** with larvae and cocoons about 4 mm long, "4 others within
  4.5 mm" may be unreachable. The threshold part of D9 was not decided.
- **Recommended:** restate `BROOD_SETTLED` as a covered share of the surface
  around the item, swept.
- **Decide:** before phase 3.

### D55. The entrance neck
- **Documents:** 01 (open question 8, `ENTRANCE_NECK_LEN`), 18; D2, X28.
- **Question:** with no cap, the 3 mm entrance (D2) sits on top of the 4 mm
  founding shaft that must pass the queen. How long is the 3 mm neck?
- **Options:** (a) 7.5 mm, the old cap depth; (b) the whole shaft at 3 mm
  (passes the queen only with a gaster allowance under 0.5 mm); (c) a short
  neck, swept.
- **Decide:** before phase 1 (world build).
- **Decided, 2026-12-13:** no neck (owner): the founding shaft is one tube of diameter `ENTRANCE_W`, 3 mm, swept 2.5–5 mm; the founding queen digs her own tunnel and plugs it [sec] (note 19), so it is as wide as she needs. `ENTRANCE_NECK_LEN` retired. At 3 mm the shaft passes her with a gaster allowance up to 0.5 mm.

### D56. Body dimensions still unset
- **Documents:** 16 (open questions 6, 7), 10, 11, 01; X27, D3, D9.
- **Question:** X27's contact rule needs outlines, but three numbers have no
  value: the worker body radius `BODY_R` (about 0.5 mm implied by "about 2 mm
  side by side"; head width 0.93 mm, Seifert 1992), the queen's capsule length
  (8–11 mm only [?]), and brood item widths (spec 10 declares lengths only).
- **Recommended:** `BODY_R` from worker head width (about 0.47 mm, [E] via
  arithmetic); queen length and brood widths as FREE with keeper-level
  defaults, swept; a measurement search for queen length (Seifert gives head
  and mesosoma only).
- **Decide:** before phase 1 (the engine's outlines).
- **Decided, 2026-12-13:** the defaults (owner): worker `BODY_R` 0.47 mm (half the measured worker head width, Seifert 1992); `QUEEN_BODY_LEN` 9 mm, swept 7–10 mm (published 6.6–10 mm; one paper 9.66 mm [sec]); brood item width `BROOD_WIDTH_FRAC` 0.5 of length, swept 0.3–0.7, FREE (no measurement found).

### D57. Resolution ladder
- **Documents:** plan §3.1 and §8 (resolution convergence), specs 01 and 16
  (`GEOM_RES`), `docs/VOXEL-ENGINE-STUDY.md` §6.
- **Question:** the owner's earlier default was 0.2 mm with a 1 / 0.5 / 0.2 mm
  convergence study; the voxel study proposed a halving ladder.
- **Evidence:** per-ant cost barely depends on resolution (23% from 1 to
  0.2 mm, measured in Node); edits, flood fills, snapshots and cache residency
  are 6–14× costlier at 0.2 mm; the *L. niger* CT targets were measured at
  about 0.45 mm pixels and 0.8 mm slices.
- **Decide:** before phase 1.
- **Decided, 2026-12-13:** ladder 1 / 0.5 / 0.25 mm (owner). `GEOM_RES`
  default 0.25 mm for watched runs and any run measured for architecture;
  ensembles at 0.5 mm unless the convergence study shows a result moves; a
  matched subset at 0.25 mm shows tunnel width and clearance-limited
  behaviour converge.

### D58. Parameter disagreements between specs
- **Documents:** found while building `spec/parameters.toml`; the registry marks
  each as `disputed` or `unresolved`.
- **Items:** `MEM_DECAY` (03 drops it; 06 and 18 reuse 0.45);
  `BROOD_DROP_R` (03 keeps 2 mm; 10 removes it); the queen's start offset (11
  keeps 8 mm; 01 puts her on the chamber floor); eclosion stores (05 defaults to
  0; 09 sweeps with no default — the open X14); `Q_BASAL` and `Q_FAT0` units
  (11 in fat units, 14 in crop units — the open D26); about 13 v1.x literals
  that a spec lists without a v2 fate.
- **Recommended:** settle each with its owning document when that subsystem is
  built; none blocks phase 1.
- **Decide:** before phase 3.

Also noted, not separate decisions: the new clock gives a forager about 97 trips
per sim-day (v1.x 0.45), so v1.x's "transport binds before supply" may reverse
(spec 15; measure it, do not tune it back); spec 03's winter `DORMANT_T`
arithmetic was done without the soil wave and needs redoing.

---

## Raised and decided with the review plan (2026-12-22)

The review of 2026-12-22 (`docs/review-2026-12-22/`) found that phase 1 could not
be built as the specs stood. Its plan was accepted as a whole by the owner the
same day; "Q" numbers are the questions in its section 2.

### X31. The pose of an ant
- **Kind:** contradiction (review findings A1, A17).
- **Documents:** 16, 01, 11; plan §3.2; targets T-INV-06, T-1-03.
- **Question:** spec 16 put her middle "on the surface" and also "at standing
  height"; as one rigid capsule she cannot turn a corner in a tunnel under
  1.9 mm or turn round in a dead end.
- **Decide:** before phase 1.
- **Decided, 2026-12-22:** three beads, each held at standing height; she fits
  where each has room, less a declared voxel error; she may turn on the spot;
  declared holes are rounded up when built. The queen likewise, allowance
  0.25 mm (owner, with the review plan).
- **Tried first:** `evidence/results/S-body-pose.txt`. It changed the rule twice.
  A heading must be **rotated** round a curve: projected, 40% of the ants left
  the founding chamber; rotated, more than 99%. And the correction to standing
  height **may not undo a step**: at 0.5 mm it held 42% of the ants at a bend with
  no tick counted as blocked. A tolerance band for the height, the first remedy
  tried, was worse: 17% got round the bend at 0.25 mm, against 100% without it.
  It parks every bead on the limit.
- **Changed when built, 2026-12-22 (step 5.2):** (1) a worker whose cheap walk
  finds no pose that fits looks again the careful way before she counts as
  blocked; T-1-03 fails without it. (2) The founding cavity is no longer rounded
  up like any hole: that made the shaft up to 1.7 voxels too wide, against
  T-1-06, which allows one. Its axis lies on the middle of a voxel and the shaft
  is rounded up only as far as T-1-06 lets it be (document 01 step 6). (3) The
  careful walk finds its slope from distances, not from the footprint normal.
  (4) At the sides of the world her middle bead stays an arm's length away
  (document 01 step 15; step 5.3): with every bead allowed up to the side, ants
  came to stand there for good.

### X32. Dropping, settling and partly full voxels
- **Kind:** contradiction (review findings A3, A4, A5, A13).
- **Documents:** 17, 01, 07, 08; plan §3.1, §3.3.
- **Question:** the edit function had no way to drop a pellet; spoil looser than
  soil created soil; settling had no algorithm and could hang in the air; the
  spec and the plan removed voxels in different orders.
- **Decide:** before phase 1.
- **Decided, 2026-12-22:** soil is counted in ledger units everywhere; a dropped
  pellet fills the free supported places nearest where it lands, outside every
  body, or the drop is refused; one voxel order; every settling move ends
  strictly lower and what waits is saved; only exposed pellets are touched, 26 at
  most (owner, with the review plan).
- **Tried first:** `evidence/results/S-settling.txt`: settling always stopped,
  soil was conserved exactly, slopes within 4 degrees of the one asked for.
- **Added in step 5.1, 2026-12-22:** a voxel can hold a mixture. The first store
  allowed one material to a voxel, and at 1 mm no pellet could then be put back
  into a dug tunnel: all 80 of its open voxels held crumbs of soil. And a pellet
  goes only to places reached through open space, or it would pass a thin wall.
- **Added in step 5.6, 2026-12-22,** by whoever built the step; the owner can reverse
  them. (1) She never touches more pellets than there is loose spoil for: a lone
  pellet has five bare faces and would have counted as five (spec 17 step 3).
  (2) Of the waiting list the lowest piece is always next, not one pass after
  another: a seventh of the moves for a tower (step 10). (3) Spoil does not slide
  between two solids that meet at an edge (step 9b).

### X33. How a mark is stored
- **Kind:** contradiction (review findings A10, B4).
- **Documents:** 04, 07, 08; plan §3.4; X15, D42.
- **Question:** 16-bit values with frequent decay never let a trail end, and the
  use mark rounds to zero.
- **Decide:** before phase 1.
- **Decided, 2026-12-22:** 32-bit steps of 10^-6 per mm2, a decay pass every 60
  motion-seconds, rounding without bias; the use mark counted in whole ant-ticks
  (owner, with the review plan). Checked in `evidence/results/E-field-format.txt`.
- **Added, 2026-12-22, step 5.4:** a pass is never longer than a twentieth of a mark's own
  decay time. The check had only tried marks that nobody renews; at 37 motion-seconds
  one that is being laid came out 22% too strong (`experiments/gates/5.4-marks.txt`).
  At 2,820, the default of the trail, nothing changes. The use mark has no lower
  limit (document 04 step 17).

### X34. Rest as a drawn time
- **Kind:** open (review finding E4).
- **Documents:** 19, 03; plan §3.2, §3.5, §3.7.
- **Question:** a resting ant costs about 70% of a walking one. Letting her sleep
  changes how random numbers are drawn, so it must be settled before the tick
  loop is written.
- **Decide:** before phase 1.
- **Decided, 2026-12-22:** she draws the time of her next event and draws again
  when a rate may have changed. This is the definition, not a switch, so there is
  one state hash (owner, with the review plan).
- **Added in step 5.6, 2026-12-22:** a rate that changes with nothing to tell her is
  added at the most it can be, and what it is is asked when it might happen (spec 19
  step 6a). Exact, by gate 2.7 (`experiments/gates/5.6-rest.txt`). Waking everyone near
  each pellet moved, as first built, made her count pellets whenever someone brushed
  past her.
- **Changed in step 5.7, 2026-12-22,** by whoever built the step; the owner can reverse it:
  the same goes for every rate that reads a sense, contact with nestmates too, and nothing
  that happens beside a resting ant wakes her. No chance changes by it
  (`experiments/gates/5.7-rest.txt`). Before, 370 of 2,500 sleepers were woken in every tick
  because someone passed, and a nest half asleep cost 65 to 84% of one awake; now it is half.

### X35. How many targets decide a release
- **Documents:** targets.md; plan §8. **Question:** about 85 targets had to pass
  together, which rejects a correct model more often than not.
- **Decide:** before phase 1 (targets are fixed before any v2 output).
- **Decided, 2026-12-22:** 10 to 15 targets decide; the rest are measured and
  reported (owner, Q2).
- **Applied:** the same day: `spec/targets.md` 1.7, 1.11 and 1.12. There are 15.

### X36. What the dormancy step must prove
- **Documents:** 12, 13; targets.md; plan phase 3h. **Question:** the
  dissociation test is passed by a script with no ants, because the clock's
  length is a parameter.
- **Decide:** before phase 1 (targets are fixed before any v2 output).
- **Decided, 2026-12-22:** colony results that can fail: cohorts survive winter,
  resumption depends on depth, the colony persists or not at 200 and 250 days.
  The clock is recorded as an assumption (owner, Q7).
- **Applied:** the same day: `spec/targets.md` section 12 (T-3h-01 to T-3h-08) and T-3h-12.
  The last one gates at 3i, not 3h: until ants die of age no colony can fail to persist.

### X37. The smallest acceptable first cohort
- **Documents:** 11, 09; targets.md. **Question:** one worker counted as a pass.
- **Decide:** before phase 1 (targets are fixed before any v2 output).
- **Decided, 2026-12-22:** a median of at least 8 workers at 20 and at 24 °C, until
  a published *L. niger* count is found (owner, Q8).
- **Applied:** the same day: T-3a-04.

### X38. Walking costs no energy
- **Documents:** 05, 14, 15. **Question:** a trip costs a forager nothing beyond
  her resting upkeep.
- **Decide:** before phase 3.
- **Decided, 2026-12-22:** not in 2.0. It is stated openly and empty trips are
  counted. No source gives a value, and adding one is a rule change that needs its
  own control (owner, Q11).
- **Applied:** not yet; step 3c (plan item 7c).

### X39. Correcting the text of the frozen page
- **Documents:** `CONTROLS.md`, `formica.html`, the Field Manual.
- **Decide:** can wait.
- **Decided, 2026-12-22:** text and styling may be corrected; the simulator script
  stays byte for byte the same (owner, Q10).
- **Applied:** the same day (plan stage 1).

### X40. How often she looks about her
- **Kind:** open (found in step 5.5).
- **Documents:** 16 step 19a, 18 cues D and E; plan §3.2.
- **Question:** open sky and the passages around her are the two dear senses, and
  the specs did not say when she has them. Asked in every tick by every walking ant,
  counting passages costs 1.5 to 12 times what everything else about her does
  (`experiments/gates/5.5-senses.txt`).
- **Options:** (a) every tick; (b) once every so many mm of path; (c) every tick, but
  worked out anew only now and then and called a cache.
- **Not (c):** the plan allows no approximate cache, because nobody could say what
  the rule then is.
- **Decide:** before phase 3.
- **Decided, 2026-12-22, step 5.5:** (b), by `LOOK_EVERY`, 2 mm, FREE, swept 0.5 to 4.
  It is by path and not by time, so it does not depend on the tick, and cold does
  not make her miss a junction. Taken by whoever built the step; the owner can
  reverse it.

### X41. Who acts first within a tick
- **Kind:** contradiction.
- **Documents:** plan §3.7; 03 open question 6.
- **Question:** when two want the same soil in one tick, one has to come first. The
  plan said the lower id. Ids are given at birth and never again, so in every dispute
  the older ant would win.
- **Decide:** before phase 3.
- **Decided, 2026-12-22, step 5.5:** an order drawn anew each tick, keyed like any
  other draw, so a run is still its seed. Taken by whoever built the step; the owner
  can reverse it.

---

## Appendix A — lesson names proposed (not yet in `lessons.md`)

Proposed by the reconciliation passes; `lessons.md` was not edited.

| Name | Test | Docs |
|---|---|---|
| `established_queen_can_starve` | an established queen pays upkeep from her own stores in every phase; one with no workers starves before `Q_LIFE_DAYS` | 11, 14 |
| `workerless_queen_is_reported` | time with a live queen and no live worker or brood is logged per run, and runs that enter it are flagged | 02 |
| `queen_lifespan_variance_is_declared` | the queen's death day has a declared spread, or the spec states it has none | 11 |
| `queen_is_fed_by_contact_alone` | with no feeding radius beyond `CONTACT_R`, an established queen's crop stays above starvation, founding and mature | 19 |
| `per_tick_decay_is_stated_per_unit_time` | no decay factor is applied per tick | 11 |
| `evaporation_is_a_scheduled_pass` | decay is exact for elapsed time | 04 |
| `founding_year_excluded_from_steady_state` | steady-state dormancy statistics exclude the founding spell | 12 |
| `dormancy_onset_measured_on_last_egg` | onset is the last egg before a halt, attributed to clock or thermal stop; the flag is never a result | 12 |
| `warm_arm_founds_before_it_is_compared` | a warm-vs-seasonal comparison is reported only where both arms founded | 12 |
| `warm_arm_differs_only_in_temperature` | the pair shares the food calendar and all else but the thermal scenario | 02 |
| `founding_cohort_escapes_the_first_halt` | at the chosen `Q_GLASS0`, no founding larva halts at 20 or 24 °C | 13 |
| `halted_larva_is_not_fed` | a diapausing larva gets no meal and is excluded from the stalled readout | 13 |
| `declared_parameter_is_read` / `declared_threshold_is_read` | every registry parameter has a reader, or the lint fails (`DORMANT_T`, `PREY_UNIT`, `LARVA_PROTEIN`, `BROOD_SORT_RATE`) — **one name to be chosen** | 02, 03, 06, 14 |
| `comment_names_a_real_parameter` | every constant named in a comment or the Field Manual exists (`:321-322` names a nonexistent `DIG_DENS_LO`) | 07 |
| `one_threshold_one_input` | each threshold is compared with exactly one declared temperature input | 02 |
| `no_store_is_created_from_nothing` | no store gains without a debit elsewhere | 11, 14 |
| `newborn_stores_have_a_source` | crop and fat at eclosion are a counted term, or zero | 05, 09 |
| `fat_does_not_leak_into_the_crop` | mobilised fat pays only its owner's metabolism | 14 |
| `sugar_budget_closes` | sugar in minus out equals the change in crop plus fat, every sample | 05 |
| `paid_for_egg_exists` | a queen store is debited only in the action that creates the egg | 09 |
| `every_brood_exit_is_counted` | every brood exit has a named counter; laid closes per kind | 09 |
| `meal_is_conserved` | protein meals created = eaten + lying + carried (+ spoiled), every sample | 06 |
| `food_is_never_teleported` | every protein move is a carry | 05 |
| `food_is_never_destroyed_unnamed` | food leaves only through a named sink | 05 |
| `larder_has_no_cap` | no limit on meals lying in the nest | 05 |
| `death_drops_what_she_carries` | items held at death appear on the surface; crop and fat go to a named sink | 03 |
| `item_has_one_carrier` | an item has at most one carrier, by id, every tick | 06 |
| `no_item_teleports` | an item never moves farther per tick than its carrier | 06 |
| `target_is_not_a_hold` | a fetch or delivery target never sets or clears another ant's hold | 06 |
| `listed_larva_is_feedable` | every larva detectable as hungry is feedable; one threshold | 06 |
| `larval_contact_mobilises_foragers` | with queen begging off, protein departures still follow larval hunger | 03, 06 |
| `partner_is_chosen_without_reading_crops` | a donor's choice reads no crop beyond the transfer itself | 05 |
| `v1_rate_is_rederived_at_contact_range` | every v1.x rate whose reach shrank to `CONTACT_R` is re-swept, not copied | 03 |
| `timeout_declares_its_clock` / `walk_timeouts_scale_with_speed` | every timeout states its clock and buys the same path at every activity — **one name to be chosen** | 03, 06 |
| `one_budget_one_scaling` | a budget read in two places uses one scaling (`TRIP_MAX` at `:1055`, `:1187`) | 03 |
| `whole_colony_does_not_empty` | when the colony is hungry, a nurse force stays inside | 03 |
| `idle_ant_outside_goes_home` / `idle_ants_come_home` | no state-0 ant stays outside past a declared dwell — **one name to be chosen** | 03, 18 |
| `no_ant_knows_a_coordinate` | no program reads the entrance, queen or brood position | 03, 18, 19 |
| `return_does_not_depend_on_queen_position` | state 5 ends on contact or budget with the queen's position randomised | 18 |
| `open_sky_is_false_in_a_vertical_shaft` | no open-sky sense in a shaft deeper than `SKY_HEIGHT` or a chamber under one | 18 |
| `unread_signal_is_not_a_mechanism` | a state variable no rule reads is a readout or is removed (v1.x `qp`) | 19 |
| `trails_are_never_erased` | field values fall only by evaporation | 04 |
| `deposit_is_per_distance_walked` | deposit per mm is independent of tick length and temperature | 04 |
| `fields_die_with_their_surface` / `fields_do_not_outlive_their_surface` | dug or buried surface takes its field values with it — **one name to be chosen** | 02, 04 |
| `field_is_a_density_not_a_cell_value` | trail statistics agree at `FIELD_RES` 2, 1 and 0.5 mm | 04 |
| `declared_width_is_built_width` | a feature built from a declared dimension measures it to within `GEOM_RES` | 01 |
| `world_boundary_contact_is_reported` | any dig exposing the soil floor or sides is logged | 01 |
| `fill_keeps_body_clearance` | after any fill, every place a body of `BODY_R` could reach is still reachable | 08 |
| `nest_stops_growing_when_colony_shrinks` | after a sustained fall, void per worker rises no more than the loss explains | 08 |
| `pellet_unit_is_declared_with_the_clock` | the real-pellet equivalent of one load is reported with `DAY_SECONDS` | 07 |

## Appendix B — parameter names to register in `parameters.toml`

> **Superseded, 2026-12-13.** `spec/parameters.toml` is now the registry (355
> entries, all names from this appendix and the spec Parameters tables). This
> appendix is kept as written at the first reconciliation; eight of its values
> were overtaken by later decisions: `CAP_THICKNESS` (removed, X28),
> `ENTRANCE_W` 10 mm (3 mm, D2/D55), `FOUND_SHAFT_D` 4 mm (3 mm, D55), `Q_REACH`
> (retired, X27), `soil_wave` off (on, X9), `FILL_CHECK_R` (removed, D8),
> `DIG_FOOTPRINT_R` (not needed, D7), `GEOM_RES` 0.2 mm (0.25, D57).

All FREE unless marked. Values are proposals from the documents; the registry
was not edited. Where a name replaces a `LITERAL_*` record, the documents give
the mapping.

- **World (01):** `ARENA_X`, `ARENA_Y` 2,560 mm; `SOIL_DEPTH` 1,000 mm;
  `CAP_THICKNESS` 7.5 mm; `AIR_HEIGHT` 320 mm; `NEST_THICKNESS` (slab 5 mm,
  swept 3–10); `ENTRANCE_POS` centre; `ENTRANCE_W` 10 mm (2.5–20);
  `FOUND_DEPTH` 25 mm; `FOUND_CHAMBER_D` 16 mm; `FOUND_CHAMBER_H` 6 mm;
  `FOUND_SHAFT_D` 4 mm; `FOUND_PLUG_LEN` 0; `QUEEN_BODY_LEN`, `QUEEN_BODY_R`
  (named only). `GEOM_RES` 0.2 mm is defined in 16.
- **Temperature (02):** `SOIL_DIFFUSIVITY` 0.5×10⁻⁶ m²/s [E, note 15], swept
  0.35–0.8×10⁻⁶; `DAMP_DEPTH` derived (2.24 m); switches `soil_wave` (off) and
  `activity_input` (local); `NEST_OFFSET` 0.8, `THERM_ZERO` 10, `THERM_HI`
  1.25, `CHILL_COLD_RATE` 0.6 (renamed literals); `AMBIENT_FIXED` 22 °C.
  `SOIL_TAU` becomes 35 mm; `termination` is renamed `chill_rate`.
- **Worker (03):** `SCOUT_STRAIGHT_FRAC` 0.45; `OUTBOUND_MAX`, `RETURN_MAX`,
  `RETURN_INWARD_MAX` (mm); `LEAVE_RATE_P` 1.6, `LEAVE_RATE_S` 1.1; `NEST_BOUND_HP`
  0.5; `READY_FLOOR` 0.10; `BROOD_DROP_R` 2 mm; `MEM_ARRIVE_R` 3.5 mm. Budgets
  restated as path: `TRIP_MAX` 678 mm, `BROOD_CARRY_MAX` 35.2 mm, `DIG_PATIENCE`
  44 mm, `FETCH_TMAX` 132 mm.
- **Fields (04):** `FIELD_RES` 1 mm (declared; convergence); `MARK_STRIP_W`
  2.5 mm; `TRAIL_Q_PREY` 0.30, `TRAIL_Q_BASE` 0.4; `TRAIL_MIN_CROP` 0.05;
  `EXPLORE_TRAIL_GAIN` 0.35; `TRAIL_NOISE_REF` 1.6; `TRAIL_LOST` 0.0032 per mm²;
  `TRAIL_LOST_RATE` 0.068 per mm; `FIELD_EPS` (implementation). Changed values:
  `TRAIL_BASE` 0.2 and `HOME_DEP` 0.082 per mm walked; `TRAIL_MAX` 1.44 and
  `HOME_MAX` 0.48 per mm²; `HOME_GAIN` 5.31; `TRAIL_EVAP` 16.7 and `HOME_EVAP`
  37.0 motion-s (e-folding); `TRAIL_BOOST_RANGE` 17 mm.
- **Nutrition (05):** `TROPH_MIN_CROP` 0.02; `STARVE_RATE` 0.020 per sim-day;
  `INTAKE_MIN` 0.01; `PREY_PASS` 0.547; `Q_FEED_RESERVE` 0.20.
- **Larval demand (06):** `LARVA_HUNGER_PER_DD` 0.023; `LARVA_BEG` 0.85;
  `NURSE_RATE` (to re-derive).
- **Brood development (09):** `LARVA_STALL` 1.0, `LARVA_STARVE` 6.0,
  `LARVA_STARVE_HAZARD` 0.10 per sim-day; `TROPHIC_EGG_LIFE`; `BROOD_STAGE_MAX`;
  `SIZE_FROM_FEEDING`; `HAZARD_FROM_RECORD`; `GOMPERTZ_A`, `GOMPERTZ_B`;
  `ECLOSION_CROP`, `ECLOSION_FAT` (default disputed — X14). Retired:
  `EARLY_LIFE`, `LATE_LIFE`, `LITERAL_nanitic_population_cutoff`,
  `LITERAL_lifespan_spread`.
- **Brood sorting (10):** `BROOD_PICK_FLOOR` 0.12; `BROOD_SENSE_R` 4.5 mm;
  `BROOD_T_MARGIN` 0.4 °C. Changed: `BROOD_SIGMA` [3.5, 14, 8] mm;
  `BROOD_CARRY_MAX` 1.6 motion-s, activity-scaled; `BROOD_SETTLED` 4.
- **Excavation and fill (07, 08):** `DIG_REFRACT_GATE` 0.5; `DIG_SEEK_MIN`;
  `USE_SENSE_R` 4.5 mm; `USE_INIT` 0; `FACE_R` (head scale to 4 mm);
  `DIG_FOOTPRINT_R` (only under D7 option a); `FILL_SEEK_MAX`; `FILL_CHECK_R`;
  `FILL_FETCH_P` (variant). Converted: `DIG_USE` 0.068, `DIG_USE_SPAN` 0.043,
  `FILL_USE` 0.0037, `FILL_SPAN` 0.0037 ants/mm²; `DIG_PATIENCE` 2.0 motion-s.
  Removed: `PELLETS_PER_VOXEL`, `nestMin`.
- **Queen (11):** `Q_REACH` 8 mm (4–12); `Q_MEAL_CROP` 0.0207; `Q_CANNIB_EFF`
  ≤ 1; `Q_SUPPLY_TAU`; and the names kept from the earlier draft, each mapped to
  its `LITERAL_*` record in the document: `Q_CANNIB_AT`, `Q_LAY_FAT_FLOOR`,
  `Q_FOUND_RATE`, `Q_TROPHIC_FRAC`, `Q_FAT_REGAIN`, `Q_FAT_REGAIN_AT`,
  `Q_SOLICIT_DECAY`, `Q_SOLICIT_BELOW`, `Q_SUPPLY_SAT`, `Q_BRAKE_EGG_W`,
  `Q_BRAKE_N`, `Q_LATE_EGG_RATE`, `Q_LATE_EGG`. `Q_QP_*` retired.
- **Dormancy (12, 13, 14):** `Q_GLASS0` 80 sim-days (0–150); `FAT_EFF` 1.0;
  `COLD_MEMORY_DECAY`, `COLD_MEMORY_BLOCK`; `FAT_URGE_BASE`, `FAT_URGE_COLD`.
- **Environment (15):** `APHID_ESTAB_START` −0.17, `APHID_ESTAB_END` −0.02,
  `APHID_SEASON_END` +0.29 (fractions of `YEAR` from the thermal peak; dates
  [E], mapping FREE); `APHID_AUTUMN` (off); `APHID_DENSITY` 71–190 per m²;
  `PREY_ARRIVAL` 8.6 per m² per sim-day; `PREY_DD_BASE` 10 °C,
  `PREY_DD_WINDOW` 30 sim-days; `FOOD_R_MIN` 117.5, `FOOD_R_MAX` 165 mm;
  `FOOD_SENSE_R` 10 / 5.5 mm; `food_phenology` (calendar). `APHID_LIFE` becomes
  14–70 sim-days × `YEAR`/365.
- **Homing (18):** `ROUTE_WAYPOINTS`; `ROUTE_SPACING` (4–40 mm);
  `ROUTE_GIVEUP`; `FORAGER_MARK_DEP`; `FORAGER_MARK_MEMORY`; `FORAGER_MARK_TAU`;
  `NEST_MARK_THRESHOLD`; `SKY_HEIGHT` about 20 mm; `SKY_OPEN_FRAC` 0.5.
- **Contact (19):** `LEAVE_BASE`, `STOP_BASE`, `LEAVE_BROOD_K`,
  `LEAVE_NESTMATE_K`, `LEAVE_QUEEN_K`, `LEAVE_MARK_K`, `LEAVE_FORAGER_K`;
  `QUEEN_WALK_SPEED` 1.75 mm per motion-s × activity (replaces
  `LITERAL_queen_speed`); `BROOD_ODOUR_R` 0 (off; variant 4.5–30 mm).

## Appendix C — the five most consequential decisions

Each pass named its own five; these recur or gate the most.

1. **Contact radius and re-deriving the v1.x rates (D5).** Every interaction in
   v2 depends on it, and the only working protein trigger in v1.9.2 loses most
   of its reach.
2. **The established queen's energy budget (X1).** Decides whether a lone queen
   outlives her workers in both arms, and halves or restores the warm-winter
   cost the project claims.
3. **The warm arm's definition (D18).** The owed lifetime experiment is
   currently a founding failure compared with a colony, on different food.
4. **Pellet volume against the time compression (D7).** Sets the edit size the
   voxel engine serves and how tunnel width can emerge.
5. **Dormancy onset measured on the last egg (X2).** The project's best-known
   result is presently true by construction.

Close behind: open sky as a sense (X11), the exit rule (D41), home-mark
persistence (X15), in-nest place memory (X17), one currency (D26).
