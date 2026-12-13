# Formica 2 — rebuild plan

Status: **decisions in section 15 taken; nothing built yet.**
Written against `formica.html` v1.9.2, the Field Manual v1.9.2, `CHANGELOG.md`
and the three-reviewer audit of this session.

---

## 1. What this is

A ground-up rebuild. No line of v1.x code is carried over. What is carried over
is the governing constraint, the biology, the method, and the lessons in the
changelog.

Three things change at once, on purpose:

1. **The world is three-dimensional from the first commit, and behaviour is
   built in the full volume.** The v1.x side-on nest survives only as a test
   configuration (a nest one voxel thick between glass, under a full arena).
2. **The model becomes a library** with no I/O, no DOM and no renderer, built
   natively and for the browser from one source.
3. **The viewer and the lab are separate programs** that read the model and
   can never be read back by it.

### Kept

- The one rule: no ant may read a colony total, or any state it could not
  sense where it stands.
- The second-order rule: costs emerge from mechanics; no scripted penalties.
- One worker program, one queen program. No castes, no assigned roles.
- One thermal curve for every rate.
- The research posture: literature first, citations beside the rule, invented
  constants declared free and swept.
- The five non-negotiables from `CLAUDE.md`.
- The frozen controls, untouched, plus `formica.html` v1.9.2 as a third.

### Dropped

- Single file, no dependencies, no build step.
- Bit-for-bit continuity with v1.x. Every v1.x result is re-earned.
- The v1.x bugs. They are not ported; they become test cases.

---

## 2. Principles the design must enforce, not just state

The audit found that every v1.x rule was enforced only by a comment. Each
principle below names the mechanism that enforces it.

| Principle | Enforced by |
|---|---|
| No ant reads a colony total | Programs receive a `Senses` value and nothing else. Colony statistics live in a crate the model crate cannot depend on. CI fails on a forbidden import. |
| "Local" has a definition | Every sensing call takes a radius checked against a declared maximum per sense (contact, antennal, visual). The maxima are in the spec with their evidence. A run records the largest radius each rule actually used. |
| One thermal curve | `thermal` is the only module allowed to turn a temperature into a rate. Lint forbids arithmetic on temperature elsewhere in the model. |
| Clocks never mix | Motion time and development time are distinct types. Multiplying one by the other does not compile without an explicit conversion. |
| Costs emerge | No rule may subtract from a store without a named physical process. Every store has a conservation budget checked on every run. |
| A mechanism that never fires is broken | Every rule has a fire counter. The lab flags any rule with zero fires in a run where its preconditions occurred. |
| No trap states | Every state has a declared exit condition and a maximum expected dwell. The lab flags time-averaged occupancy and dwell outliers per state. |
| Time-average, never snapshot | The stats layer exposes only windowed aggregates. There is no API to read a single sample into a report. |
| Free parameters are declared | A parameter is a typed record: value, unit, evidence class (literature / keeper consensus / contested / free), citation, sweep range. A bare numeric literal in a rule fails lint. |
| Runs replay | Seed, config hash, engine version and commit are in every run manifest. The same manifest produces the same bytes natively and in the browser. |

---

## 3. Design decisions fixed now

These are the choices that would force a rewrite if made late.

### 3.1 Space

- **Voxel grid at 0.2 mm.** Chosen after the nest-architecture research
  (`spec/research/11`): real *Lasius* tunnels are 1.7 to 3.7 mm across,
  chambers 4.4 to 7.6 mm thick, and nests hold 0.04 to 0.08 cm3 of void per
  worker. At 0.2 mm a tunnel is 9 to 18 voxels wide and a worker about 20
  voxels long, so tunnel and chamber shape are resolved, not implied.
- **Resolution is a parameter, and no rule may mention a voxel.** Every
  length in a rule is in millimetres. The same colony can be run at 0.2, 0.5
  or 1 mm, and a convergence study (section 8) shows which results depend on
  resolution. Ensembles run at the coarsest resolution that passes it.
- **Default world:** 2.56 m square arena over 1 m of soil, with no rock cap:
  soil runs to the surface everywhere (OPEN-DECISIONS X28). That is
  12,800 x 12,800 x 5,000 voxels, about 8 x 10^11, so storage is sparse and
  hierarchical by necessity: undisturbed soil and open air are implicit, and
  only voxels near a surface an ant has changed are stored. A mature colony's
  nest is of the order of tens of millions of stored voxels.
- **Soil depth is 1 m (`SOIL_DEPTH` 1,000 mm).** Any dig that reaches the
  floor or the sides of the soil block is logged, not prevented (OPEN-DECISIONS
  D4).
- **One founding entrance at the arena centre, tunnel-sized:** `ENTRANCE_W`
  3 mm, swept 2.5–5 mm (research note 19; OPEN-DECISIONS D2). It is the top
  of the founding shaft, one tube of the same width with no neck (D55).
  Body sizes: worker radius 0.47 mm, queen 9 mm long, brood width half its
  length (D56). Extra entrances
  may emerge where digging breaks through to the surface: they are kept and
  counted (log column `entrances`), never prevented.
- **Materials:** air, soil (diggable), loose spoil, glass (undiggable,
  transparent to the viewer; slab only). The default world has no rock
  (stones are absent biology); the v1.x rock cap, which forced every ant
  through one seam, is gone (X28).
- **Nest thickness is a parameter.** The default is the full volume. A thin
  slab between glass sheets (a keeper's formicarium, and the v1.x
  cross-section) is kept as a fast test configuration and a diagnostic, not as
  a release. The slab is a few millimetres thick, not one voxel.
- **The arena is always a full 2D surface.**
- **The v1.x grid maps to 2.5 mm per cell, not 1 cm.** v1.x claimed about
  1 cm; at that scale its 3 cells per ant is about 100 times the measured void
  per worker. At 2.5 mm, 3 cells per ant is 0.047 cm3, inside the measured
  range, and its soil column is 59 cm, inside the sourced 0.3 to 0.7 m. Every
  v1.x distance is converted on that basis.

### 3.2 Movement

- An ant is a body of real size (about 4 mm long) with a continuous position
  and orientation, held to the surface she walks on. She needs clearance: a
  gap narrower than her body is impassable.
- She walks on any surface in any orientation: floor, wall, ceiling.
- Geometry is read as a smooth surface reconstructed from the voxels, so
  walking does not stair-step at 0.2 mm.
- No hard collisions between ants in 2.0; crowding is sensed. Tunnel traffic
  with real bodies is a later, separately controlled change.
- **This is the largest engineering risk in the plan** and gets a throwaway
  prototype before anything depends on it (phase 1).

### 3.3 Granular matter

- A dig removes one pellet of soil, a blob of real pellet volume (a declared
  parameter in mm3, many voxels). Mass is conserved: soil volume is only
  removed by digging and only restored by spoil or fill.
- **Loads are single real pellets.** A load never stands for many pellets;
  the extra hauling time comes from the clock (section 3.8; OPEN-DECISIONS D7).
- **No carry timeout.** A laden ant drops her pellet with a per-second hazard:
  `DROP_RATE_BASE` 0.025 s⁻¹ plus `DROP_RATE_PER_PELLET` 0.11 s⁻¹ for each
  pellet she touches, per motion-second, times `activity`; an unladen ant picks
  up at `PICKUP_RATE_PER_PELLET` 0.029 s⁻¹ per pellet (Khuong et al. 2016,
  *L. niger*, measured for building; research note 18). Outside, the
  slope-crest rule (spec 17) still decides where spoil piles form. Drops inside
  are backfill or relay, picked up again by others.
- Dropped pellets accumulate into loose spoil voxels that settle to an angle of
  repose by a local cellular rule.
- **Closures are allowed.** Spoil drops and settling are not tested, and fills
  have no body-clearance guard: nothing forbids narrowing or sealing a passage.
  An ant whose way is blocked by loose spoil, fill or collapse digs through it
  (obstruction digging, spec 07; loose material digs faster than undisturbed
  soil). Closures are logged with their duration (log column `closures`;
  OPEN-DECISIONS X6, D8; research note 18). The topology test on digs and fills
  stays only where a spec needs it for the engine.
- The crater mound around the entrance is therefore emergent, and cannot
  saturate the way the v1.x per-cell cap did.
- Backfill takes real spoil, from wherever a pellet is found.

### 3.4 Fields

- Trail pheromone and home-range marking are stored on surfaces, sparsely, at
  their own resolution (about 1 mm, a parameter), coarser than the geometry.
- Long-term occupancy (the slow signal that drives backfill) and dig age are
  per-voxel fields with the same storage.
- Evaporation and decay are scheduled passes, never per-tick multipliers
  hidden in a rule.
- Temperature is analytic in v2.0: ambient curve plus surface warmth decaying
  with depth, as v1.x, plus the damped soil temperature wave (closed form,
  research note 15), **on by default** (`soil_wave`; OPEN-DECISIONS X9). v2.0 is
  therefore not directly comparable with v1.9.2 on anything depth- or
  temperature-dependent: every comparison with the v1.9.2 reference carries a
  `soil_wave = off` arm. Real heat conduction remains a later, separately
  controlled change (phase 10).

### 3.5 Agents

- Structure-of-arrays storage that grows. There is no silent population cap;
  reaching a configured limit ends the run loudly.
- Stable ids for every ant and brood item for life, so histories and the
  inspector work.
- Brood is three kinds of item (worker-destined, male, trophic egg), each of
  which must be able to develop or die. Nothing may be immortal.

### 3.6 Programs, senses and actions

```
fn worker(me: &AntState, senses: &Senses, rng: &mut Rng) -> Action
fn queen (me: &QueenState, senses: &Senses, rng: &mut Rng) -> Action
```

- A program reads its own state and its senses. It returns an action
  (move, deposit, pick up, drop, transfer, dig, fill, lay). The engine applies
  actions and resolves conflicts deterministically.
- `Senses` offers: contact neighbours (two bodies touch when the gap between
  their outlines is at most `CONTACT_GAP`, default 1 mm; one rule for workers,
  the queen, brood and food items; for two workers it reproduces D5's ~4 mm;
  OPEN-DECISIONS D5, X27), field samples at
  antenna points, substrate within reach, items within reach, local
  temperature, the open-sky read (the share of the hemisphere above her,
  about world up by gravity (D53), clear for
  `SKY_HEIGHT`, as spec 18 defines; `SKY_OPEN_FRAC`; OPEN-DECISIONS X11), and
  the ant's own memory. Nothing else exists to be read.
- In-nest navigation is memory plus contact marks (OPEN-DECISIONS X17;
  research note 02, addendum on Heyman et al. 2019): spec 18's place memory —
  the choices she made at junctions on the way to a few known places, which
  she repeats (X29; sensorimotor sequence learning; nothing computes a
  direction from positions) — sets the route;
  non-volatile, task-specific junction marks read by contact decide entry;
  gravity gives up and down. Borrowed from *Camponotus fellah* and declared as
  such, with `place_memory_off` and `junction_marks_off` controls. Spec 18 owns
  the rule.
- The ten v1.x states become an explicit state machine with one transition
  table in one place.

### 3.7 Randomness and ordering

- **Counter-based random numbers**, keyed by seed, entity id, tick and
  stream. An ant's draws do not depend on who was updated before her.
- Consequence: results are independent of iteration order and thread count.
  Runs can be parallelised inside one colony later without changing a single
  outcome. v1.x could not do this, and the earlier draft of this plan ruled it
  out; this design removes the reason.
- All transcendental maths goes through one pure-Rust maths library, so native
  and browser builds agree bit for bit and a run recorded on the desktop
  replays in the browser.

### 3.8 Time

- Fixed motion tick. Development in sim-days. The compression between them,
  `DAY_SECONDS`, is one declared parameter: **3,000 motion-seconds per
  sim-day** in v2 (14 in v1.x; OPEN-DECISIONS D7). That gives an average ant
  enough motion time to haul single real pellets at measured *Lasius* dig
  rates. Every v1.x rate per sim-day on the motion clock is re-derived, never
  copied: there is 214 times more motion time per sim-day.
- **The clock is a convergence parameter, like resolution.** Real-time runs
  (`DAY_SECONDS` 86,400) of founding and the first weeks of digging check that
  3,000 reproduces nest growth and behaviour; if it does not, the value steps
  up.
- The spec records what that compression distorts: it is the forager's search
  budget, and v1.x starved on geometry when it was 6.
- **Run-time consequence** (estimates, OPEN-DECISIONS D7): one 15-year
  lifetime at 5,000 workers is about 2–5 weeks on one thread (against 2–4 h at
  14), about 3–9 days with 8 threads; a 24-run matched experiment is about
  5–12 weeks on 16 threads. Flagship runs get all threads; ensembles run one
  thread per run.
- Timeouts are stated in the clock they belong to. v1.x mixed fixed-second
  timeouts with thermally scaled speed; here each timeout declares whether it
  scales with temperature.

### 3.9 Recording

- Snapshots at a configurable interval plus deterministic replay give any
  moment of any run.
- An event stream records per-ant state transitions, transfers, digs, fills,
  births and deaths.
- Output is Parquet, queried with DuckDB. A TSV exporter keeps
  `summarise-runs.py` usable during the transition.

### 3.10 Controls as rule variants

Each emergence claim needs a control. In v2 a control is a named variant of one
rule, selected in the experiment file, compiled from the same source:

- thermal-gate dormancy (the v1.1 control),
- type-blind brood carrying (the annuli control),
- global food store (the v0.1 control).

The frozen HTML files remain as the historical controls. The variants are what
make matched ensembles cheap.

---

## 4. Rule debts the spec has to resolve

The audit found places where v1.x reads non-local state. None is ported. Each
needs a local replacement, and several need research before a design is chosen.

| v1.x behaviour | Problem | Proposed direction | Needs research |
|---|---|---|---|
| Founding queen stops laying at a colony brood count | Reads a total | She counts brood within her own reach | No |
| Queen recycles brood when any larva exists anywhere | Reads a total, acts at a distance | She eats an egg within reach | No |
| Any larva eats any trophic egg anywhere | Teleport | A trophic egg must be adjacent or carried by a nurse | No |
| Founding larvae drain the queen's crop at any distance | Reads another individual's state | The queen feeds larvae within reach | No |
| Queen changes phase when the colony has one worker | Reads a total | Phase changes when a worker first feeds her | No |
| Newborn lifespan set by colony population | Reads a total | Adult size follows from how the larva was fed (sourced). The link from feeding to lifespan is unsourced and is a declared free parameter | Done: `spec/research/05` |
| Workers refuse to backfill below a global nest volume | Reads a total | Occupied space is never abandoned space; the slow occupancy signal alone decides | No |
| Brood pile location is a global average | Steers nurses, diggers and the queen | Contact rules only: nurses are slow to leave brood, isolated items are picked up. An odour field was proposed here and the literature does not support one for this species | Done: `spec/research/04`, spec 19 |
| Every worker knows where the queen is | Global position | Contact only: her signal is of very low volatility. Attendants are workers slow to leave her; nothing homes on her. A gradient was proposed here and would be invention | Done: `spec/research/03`, spec 19 |
| Every worker knows where the entrance is | Global position | Outside: her own route memory, then trail, then the home-marking gradient. Inside a dark nest: spec 18's place memory (remembered junction choices, X29) sets the route, junction marks read by contact decide entry, gravity gives up and down; borrowed from *Camponotus fellah* and declared, with `place_memory_off` and `junction_marks_off` controls (decided 2026-12-13, OPEN-DECISIONS X17) | Done: `spec/research/01`, `02` (addendum), spec 18 |
| Nurse senses a food cache 52 cells away | Radius far beyond contact | Spec 18's place memory (where she last found one) plus junction marks read by contact (decided 2026-12-13, OPEN-DECISIONS X17) | Done: `spec/research/02` addendum |
| Larder limited to 48 piles, overflow teleports | Global cap | No cap; piles are items like any other | No |
| Constant fecundity tax for a pheromone nothing reads | Scripted penalty | Removed. No cost of the signal has been measured | Done: `spec/research/03` |
| Worker eagerness on its own temperature curve | Second thermal scalar | Through `thermal` | No |
| Food supply on its own temperature curve | Third curve | A declared seasonal phenology, not a function of temperature: aphids crash in midsummer when it is warmest | Done: `spec/research/06` |
| Established queen cannot starve | Missing mechanism | Her stores obey the same budget as everyone's | No |
| Spoil haulers never give up; mound saturates | Trap state | Section 3.3: the measured drop hazard (no timeout), the slope-crest rule outside, obstruction digging through closures, plus exit conditions on every state (decided 2026-12-13, OPEN-DECISIONS X6) | Done: `spec/research/18` |
| Foragers orbit the entrance when cold | Trap state | Arrival is a region, not a point; covered by the dwell invariant | No |
| Idle ants drift onto the surface with no way home | Missing behaviour | Follows from homing by gradient | No |

"Needs research" means a web search and a cited decision in the spec before the
rule is written, as the project already requires.

---

## 5. Repository layout

```
crates/
  formica-core/     engine: world, fields, agents, senses, actions, thermal,
                    time, random numbers, snapshots. No I/O.
  formica-rules/    the worker and queen programs, brood, environment.
                    Depends on core only.
  formica-observe/  statistics, budgets, invariants, event stream.
                    Reads core. Nothing in core or rules may depend on it.
  formica-lab/      command line: run, sweep, replay, export, report.
  formica-wasm/     browser bindings.
  formica-py/       optional notebook bindings.
app/                React UI and WebGPU renderer.
desktop/            Tauri shell.
spec/               the rules specification and parameter registry.
experiments/        experiment definitions, checked in.
controls/           the three frozen v1.x builds.
docs/               this plan; architecture notes.
tools/              summarise-runs.py, legacy harness and probes.
```

The Pages deployment keeps serving the v1.9.2 page until the new viewer passes
its checks.

---

## 6. The specification (phase 0 in detail)

One document per subsystem, in a fixed shape:

- **Local rule:** what one individual senses and does.
- **What should emerge:** the colony-level claim.
- **Evidence:** each biological claim with its class and citation.
- **Parameters:** registry entries, with unit and sweep range.
- **Senses used and their radii.**
- **Stores touched and the budget they belong to.**
- **Exit conditions** for any state the rule can put an ant in.
- **Lessons:** the changelog entries that apply, each as a named test.
- **3D notes:** what changes when thickness goes above one.
- **Control:** the rule variant that falsifies the emergence claim.

Subsystems, following the Field Manual's fifteen plus what v2 adds:

1. World and terrain
2. Temperature and the thermal curve
3. The worker and its states
4. Pheromone and home-range marking
5. Trophallaxis and nutrition
6. Larval demand and the nurse fetch loop
7. Excavation
8. Backfilling and the topological safety test
9. Brood development
10. Brood sorting
11. The queen
12. The sand-glass (dormancy)
13. Larval diapause
14. Overwintering and fat
15. The environment (aphids, prey)
16. Movement on surfaces *(new)*
17. Granular spoil *(new)*
18. Homing and orientation *(new, replaces global positions)*
19. Contact signals and clustering *(new; planned as odour fields until the
    research found no support for them)*

Also produced in phase 0:

- **The parameter registry**, seeded from the v1.x `CFG` block, with every
  unlabelled literal the audit found classified.
- **The lessons list.** Each "what it cost to learn" row of the changelog
  becomes a test name, for example `orphaned_brood_develops_or_dies`,
  `fill_rule_fires`, `spoil_reaches_surface`, `reset_clears_cached_state`,
  `undefined_radius_is_an_error`.
- **The reference ensemble** (section 8).

Exit: a reader can implement any subsystem from its document without opening
`formica.html`.

---

## 7. Phases

Effort is relative: S, M, L, XL.

### Phase 0 — Specification and reference (L)
Section 6. No engine code.

### Phase 1 — Engine (XL)
1. Movement prototype: ants walking on voxel surfaces in the slab and in a
   3D test cavity. Throwaway. Decides the movement representation.
2. World, chunks, materials, voxel edits.
3. Fields and scheduled decay.
4. Agent storage with stable ids.
5. Senses with radius checking; actions with conflict resolution.
6. Thermal module, clocks as types, counter-based random numbers.
7. Snapshots and replay.
8. Granular spoil.
9. The 3D topological safety test, with a slab-mode check against the v1.x
   2D rule on generated cases, kept only where a spec needs it for the
   engine: closures are allowed (section 3.3), so it forbids no narrowing or
   sealing of a passage.
10. The damped soil wave (`soil_wave`, on by default; section 3.4).

Exit: a world of ants doing a random walk, digging at random and piling spoil,
replays identically natively and in the browser, and conserves mass.

### Phase 2 — Lab (L)
1. Run manifest and Parquet output.
2. Experiment files: arms, seeds, rule variants; matched controls by
   construction.
3. Parallel runner.
4. Budgets and invariants (section 9).
5. Report generator; the `summarise-runs.py` flags ported.
6. Equivalence tooling (section 8).

Exit: one command runs an experiment file and produces a report with every
invariant evaluated.

### Phase 3 — Behaviour, in the volume (XL)
Built from the spec in dependency order, in the full 3D nest. Each step ships
with its control variant, its fire counters, and an ensemble against its
target. Each step is also run once in the slab as a diagnostic (section 8).

| Step | Subsystem | Target it must meet |
|---|---|---|
| 3a | Founding queen, three stores, brood development | First workers on a literature timescale at 20 and 24 C |
| 3b | Trophallaxis, crop and fat | Unloading rate tracks colony hunger; global-store control differs |
| 3c | Foraging, trails, memory, environment | Trails form and decay; no trap states; cold-season occupancy sane |
| 3d | Larval demand and fetch | Hunger propagates by contact; fetch fire rate reported |
| 3e | Excavation and spoil | Volume tracks population; mound mass equals digs |
| 3f | Backfilling | Closures logged with their duration and dug through (obstruction digging); churn against the 2.5% benchmark |
| 3g | Brood sorting | Egg inside pupa inside larva, as shells; type-blind control collapses |
| 3h | Sand-glass, larval diapause, overwintering | Double dissociation against the thermal-gate variant |
| 3i | Senescence and death | Lifetime runs end; nothing immortal |

Exit: section 8 passes. This is **release 2.0: the 3D nest**.

### Phase 4 — Viewer (XL, parallel with phase 3 from the end of phase 1)
Section 10. Exit: every displayed value is verified against model state by an
automated test, and a recorded run can be scrubbed end to end.

### Phase 5 — The lifetime experiments (M)
The work the project owes, on the new engine: the warm versus seasonal
lifetime pair as an ensemble, the thermal-year sweep matched on cycles lived,
and sweeps of the declared free parameters.

### Phase 6 — Nest architecture (L)
The nest is already 3D by this point; this phase measures it against real
nests. The literature search for it happens in phase 0, so targets exist
before any output is seen.
1. Measurements only 3D allows: chamber and gallery classification, depth
   distribution, surface-to-volume ratio, mound shape.
2. Comparison with published architecture for *Lasius* and comparable soil
   nesters (casts, CT scans).
3. A written slab-versus-volume comparison: what holds in both (expected:
   dormancy timing, nutrition regulation, brood ordering) and what differs
   (expected: rings to shells, volume per ant, trail geometry, churn).

Exit: **release 2.1**, with the architecture results written up.

### Phase 7 — Desktop application (M)
Native engine behind the same UI; experiment browser; run library.

### Phase 8 — Scale (L)
Colonies at field size (v1.x cites a mean of about 5,500 workers). Profiling,
then parallelism inside one colony, which section 3.7 makes safe.

### Phase 9 — Calibration (L, optional)
Fit free parameters to literature targets with uncertainty, using ensembles and
a learned surrogate.

### Phase 10 — Absent biology (open-ended)
Middens and corpse removal, real heat conduction in the soil (the damped
soil wave itself is on from v2.0, section 3.4), relocation, alates and nuptial flight, pathogens. Middens first: they are the
leading explanation for the churn gap.

### Dependencies

```
0 ──> 1 ──> 2 ──> 3 ──> 5 ──> 6 ──> 8
       └────────> 4 ──────────> 7
                        6 ──> 9, 10
```

---

## 8. How the rebuild is validated

There is no code continuity, so validation is against results.

### Reference ensemble (phase 0)
Run on frozen v1.9.2 through the existing harness, many seeds per arm:

- seasonal and warm, to colony death;
- the six thermal years;
- time-averaged state occupancy per worker state, which v1.x never logged.

### Targets

| Result (Field Manual section 8) | v1.x value | Expectation in v2 |
|---|---|---|
| Brood ordering by stage | egg 34.8, pupa 65.9, larva 70.3; control 5.5 | Same ordering, as shells; control collapses. Radii not expected to match |
| Dormancy interval under rescaled years | 196.0 days, spread 0 | Same, by the same argument |
| Thermal-gate control | onset temperature holds, interval slides | Same, as a rule variant |
| Entrainment failure | below about 300 days | Same boundary, within one sweep step |
| Active fraction where entrained | sits on 195/year | Same |
| Gallery connectivity | never broken | Not a target: closures are allowed and dug through (OPEN-DECISIONS X6). Closures and their durations are reported |
| Brood budget | closes exactly | Closes exactly, plus sugar, protein and soil budgets |
| Cells per ant, early | 2.5 to 3.6 | Volume tracks population. The number itself will differ in 3D; the slab diagnostic should land in the v1.x band |
| Cells per ant, late | ratchets to 86 | **Must not reproduce.** Open defect |
| Spoil haulers | 23 to 35% of worker time stuck | **Must not reproduce** |
| Cold-season foragers at the mouth | about half the colony | **Must not reproduce** |
| Population level | seed and bug dependent | Not a target. Reported, compared, explained |

### The slab as a diagnostic
Because behaviour is built directly in the volume, v1.9.2 is not a release
gate: a 3D result cannot be compared number for number with a 2D one. The slab
configuration is therefore run alongside every phase 3 step, with the same
rules and no tuning, as a tripwire. If a dimension-independent result (dormancy
interval, brood ordering, budgets) fails in the slab, the rule is wrong, not
the geometry. Tuning to make the slab pass is not allowed; the volume is the
product.

### Resolution convergence
Each phase 3 step is run at 1, 0.5 and 0.2 mm on matched seeds. A result that
changes between 0.5 and 0.2 mm is resolution-dependent and is reported as
such; a result that does not is run at 0.5 mm or coarser in ensembles. This is
what keeps lifetime ensembles affordable at a 0.2 mm default.

### Method
- Metrics, tolerances and ensemble sizes are written into the spec before
  the v2 runs exist, so nothing is tuned to pass.
- Where v2 differs from v1.x, the difference is attributed: a removed bug, a
  replaced global read, or an unexplained change. Unexplained changes block
  the release.
- The two traps probably shaped v1.x population numbers. Agreement on those is
  not evidence of correctness, which is why they are not targets.

---

## 9. Invariants checked on every run

- **Budgets:** brood, sugar, protein, soil mass, ant count.
- **Solidity:** no ant or item is ever inside solid.
- **Closures:** every closure of a passage (by spoil, fill or collapse) is
  logged with its duration (`closures`); closures are allowed, not failures.
- **Entrances:** the number of openings to the surface is counted
  (`entrances`); extra entrances are kept, never prevented.
- **Soil bounds:** any dig reaching the floor or sides of the 1 m soil block
  is logged.
- **State health:** time-averaged occupancy per state; dwell distribution
  per state; flags on declared limits.
- **Rule health:** fire count per rule against precondition count.
- **Locality:** maximum radius used per sense.
- **Numerics:** no non-finite value, no negative store.
- **Replay:** a sampled run re-executed from its manifest matches.
- **Liveness:** nothing persists that cannot change (the 6,853-day larvae).

---

## 10. The viewer

### Layout
- The colony fills the window.
- Top bar: date, season, ambient temperature, play, speed.
- Year strip: the temperature curve, a marker for now, dormancy shaded.
- Side panel: four or five headline figures, then grouped sections (colony,
  brood, food, nest, queen), each with history charts.
- Timeline: scrub any recorded run.
- Explanatory text moves to a reference drawer linked to the Field Manual.

### Scene
- Terrain meshed from voxels, re-meshed per chunk when dug.
- Views: classic cross-section (orthographic, slab), top-down arena, free
  orbit, follow an ant, cutaway with a movable slice plane, and a cast view
  that renders the excavated space as a solid.
- Fields drawn by shader on the surfaces they live on, with a scale.
- Ants instanced; simple shapes far away, articulated bodies close up.
- Optional colour by task, by age, by crop, by fat.
- Brood kinds, the queen, prey, aphids and spoil each have one distinct
  shape and colour, and a legend.

### Interaction
- Click an ant, a brood item or the queen: current state, stores, age, and
  her recorded history.
- Hover a statistic to highlight what it counts in the scene.
- Experiment controls (temperature override, seasons) show plainly when they
  are inactive, and what the model is actually using.

### Data path
- The engine runs off the main thread and publishes snapshots.
- Where the host allows shared memory, the renderer reads snapshots without
  copying; elsewhere it falls back to transferred copies.

### Truth
- Each displayed number is declared once, with its definition, and tested
  against model state. v1.x showed 22.0 C for 1,200 days while the model ran
  between 7 and 24; that class of error becomes a failing test.

---

## 11. Stack

All free and open source.

| Concern | Choice |
|---|---|
| Engine and rules | Rust |
| Parallel runs | rayon |
| Browser build | wasm-bindgen |
| Results | Arrow and Parquet, DuckDB |
| UI | React, TypeScript, Vite, Zustand |
| Charts | uPlot |
| Renderer | WebGPU |
| Desktop | Tauri 2 |
| Notebooks | pyo3 bindings, optional |
| Calibration | PyTorch and sbi, optional |
| Tests | cargo test, property tests, Vitest, Playwright |

---

## 12. Process

- **Versions:** 2.0 the 3D nest, 2.1 nest architecture, 2.x lifetime results.
- **Changelog:** continues, failed attempts included.
- **Field Manual:** rewritten subsystem by subsystem as each lands, from the
  spec documents, so it cannot fall two versions behind again.
- **`CLAUDE.md` and `CONTROLS.md`:** rewritten in phase 1 for the new layout;
  the frozen-controls policy gains `formica.html` v1.9.2 and its hash.
- **CI on every push:** build native and browser targets, tests, lints
  (model isolation, bare literals, temperature arithmetic), a short seeded
  run with all invariants, native-versus-browser replay equality, and the
  frozen-control hash check that v1.x never automated.
- **Experiments are code:** definitions checked in; results reference the
  commit and manifest that produced them.

---

## 13. Where the work can run

| Work | This cloud container (4 cores, 15 GB, no GPU) | The workstation |
|---|---|---|
| Spec, engine, rules, lab | Yes | Yes |
| Small ensembles | Yes, slowly | Yes |
| Large ensembles, lifetime sweeps | No | Yes |
| Viewer logic and truth tests | Yes, software rendering | Yes |
| Judging how the viewer looks and performs | No | Yes |
| Desktop application | Build only | Yes |
| Calibration | No | Yes |

---

## 14. Risks

| Risk | Consequence | Mitigation |
|---|---|---|
| Surface movement in 3D is harder than it looks | Phase 1 stalls, and everything waits on it | Prototype first, before any other engine work |
| Replacing global reads changes behaviour | v1.x results do not reappear | Section 8 attributes every difference; controls as variants |
| A lesson lives only in v1.x code | An old bug returns | Lessons list in phase 0; reference ensemble; frozen build to consult |
| Research overturns a proposed direction in section 4 | Spec rework | It has happened before and is the point of doing research first |
| 0.2 mm geometry costs too much | Lifetime ensembles become impractical; large nests exceed browser memory | Resolution is a parameter with a convergence study; sparse hierarchical storage; large nests are desktop-only; phase 8 |
| Building straight in the volume removes the v1.9.2 comparison as a gate | A rebuild error and a genuine 3D effect look the same | The slab diagnostic in section 8; controls as rule variants; nest-architecture targets set from literature in phase 0 |
| A long build before anything is visible | Loss of momentum | The viewer starts at the end of phase 1 on a random-walk world |
| Tuning until targets pass | False validation | Targets and tolerances fixed in the spec beforehand |
| `DAY_SECONDS` 3,000 makes runs long | Run time is weeks per lifetime (about 2–5 weeks on one thread, 3–9 days on 8) and months per matched experiment (about 5–12 weeks for 24 runs on 16 threads); estimates, OPEN-DECISIONS D7 | Two-phase threading with identical results at any thread count; flagship runs on all threads, ensembles one thread per run; resolution and clock convergence studies to run ensembles at the cheapest setting that passes; short real-time runs only for founding and early digging |

---

## 15. Decisions taken

| Question | Decision |
|---|---|
| Voxel scale and default world | 0.2 mm voxels, resolution a parameter; 2.56 m arena over 1 m of soil, stored sparsely. Revised from 1 cm after the nest-architecture research |
| New biology to replace global positions (homing, brood odour, queen pheromone) | In scope. Each mechanism is researched and cited before it is designed |
| Slab first or straight to the volume | Straight to the volume. The slab is a test configuration and diagnostic only |
| Where it lives | This repository, under the layout in section 5; the v1.x builds move to `controls/` |

### 2026-12-13 decisions

Taken before phase 1; full entries, evidence and arithmetic in
`spec/OPEN-DECISIONS.md` (Decided section).

- **D5** One contact rule; every v1.x rate re-derived per contact (section
  3.6). Refined by X27.
- **X27** Contact is the gap between body outlines, `CONTACT_GAP` 1 mm
  default; one rule for every body; `Q_REACH` retired (section 3.6).
- **X28** No rock cap: soil to the surface; entrances can open anywhere
  (section 3.1).
- **X29** Place memory is remembered junction choices, not a computed
  direction (section 3.6; spec 18).
- **D53** The open-sky hemisphere is about world up (section 3.6).
- **D7** `DAY_SECONDS` 3,000 (from 14), single real pellets, real-time
  (86,400) convergence runs; the clock is a convergence parameter (sections
  3.3, 3.8, 14).
- **X11** Open-sky sense: share of the upper hemisphere clear for
  `SKY_HEIGHT` (section 3.6; spec 18).
- **X17** In-nest navigation by place memory plus junction contact marks,
  gravity for up and down; *Camponotus fellah* borrowed and declared; spec 18
  owns the rule (sections 3.6, 4).
- **Load drop** Measured *L. niger* drop hazard, no carry timeout;
  slope-crest rule outside (section 3.3; research note 18).
- **X6 / D8** Closures allowed and dug through; no body-clearance guard;
  closures logged; invariant replaced (sections 3.3, 9).
- **X9** Damped soil wave on by default in v2.0; `soil_wave = off` arm for
  comparisons with v1.9.2 (section 3.4).
- **D2** Entrance at the arena centre, `ENTRANCE_W` 3 mm (2.5–5 swept after D55); extra
  entrances may emerge and are counted (section 3.1; research note 19).
- **D3** Queen size from Seifert 1992 (research note 19).
- **D4** 1 m of soil, floor and side contact logged (section 3.1).
- **D9** Brood size declared per stage, [C] defaults, swept.
- **X10** The thermal rate function is `activity` everywhere.
- **D11** `MARK_STRIP_W` 2.5 mm default, body width swept.
