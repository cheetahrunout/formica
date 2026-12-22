# Formica 2 — rebuild plan

Status: **phase 0 closed; phase 1 may start** (step 5.0 below). Decisions taken: section
15 and `spec/OPEN-DECISIONS.md`. No engine code yet. The review plan
(`docs/review-2026-12-22/PLAN.md`) stays the work list for phases 2 and 3, its stages 6
and 7; for phase 1 this file is.
Written against `formica.html` v1.9.2, the Field Manual v1.9.2, `CHANGELOG.md`
and the three-reviewer audit of this session. Revised 2026-12-13 from
`docs/VOXEL-ENGINE-STUDY.md` under the owner's decisions (section 15).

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
| Runs replay | Seed, config hash, engine version and commit are in every run manifest. The same manifest produces the same bytes natively and in the browser; CI compares a state hash every N ticks between the native and wasm32 builds (section 3.7). |

---

## 3. Design decisions fixed now

These are the choices that would force a rewrite if made late.

### 3.1 Space

- **Voxel grid on a factor-of-two ladder: 1, 0.5 and 0.25 mm**
  (OPEN-DECISIONS D57, after the voxel study; the ladder was 1 / 0.5 / 0.2).
  `GEOM_RES` defaults to **0.25 mm for watched runs and architecture runs**;
  **ensembles run at 0.5 mm** unless the convergence study (section 8) shows
  a result moves between 0.5 and 0.25 mm. The scale was chosen after the
  nest-architecture research (`spec/research/11`): real *Lasius* tunnels are
  1.7 to 3.7 mm across, chambers 4.4 to 7.6 mm thick, and nests hold 0.04 to
  0.08 cm3 of void per worker. At 0.25 mm a tunnel is 7 to 15 voxels wide, a
  4 mm worker 16 voxels long and a 0.25 mm3 pellet exactly 16 voxels, so
  tunnel and chamber shape are resolved, not implied; each step of the ladder
  halves the voxel, so convergence can be extrapolated. Why not coarser for
  everything: at 0.5 mm the 95th-percentile distance error of the
  reconstructed surface is 0.15 mm, a third of `BODY_R`, so "does she fit
  through this gap" becomes noisy (study 4.2). Why 0.5 mm is enough for
  ensembles: the *L. niger* CT targets were themselves measured at 0.45 mm
  pixels and 0.8 mm slices (study 6).
- **Resolution is a parameter, and no rule may mention a voxel.** Every
  length in a rule is in millimetres. The same colony can be run at 0.25, 0.5
  or 1 mm, and a convergence study (section 8) shows which results depend on
  resolution.
- **Default world:** 2.56 m square arena over 1 m of soil, with no rock cap:
  soil runs to the surface everywhere (OPEN-DECISIONS X28). At 0.25 mm the
  soil alone is 10,240 x 10,240 x 4,000 voxels, about 4 x 10^11, so storage is
  sparse and hierarchical by necessity. A mature colony's nest (5,000 workers,
  about 290 cm3 of void) is about 18 million air voxels at 0.25 mm and about
  0.22 m2 of wall (study 2.2, synthetic nest; our arithmetic for 0.25 mm).
  How it is stored is below.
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
- **Materials:** air, soil (diggable), loose spoil, fill (soil put back by
  ants), glass (undiggable, transparent to the viewer; slab only). The default world has no rock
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

**Storage** (voxel study sections 1 and 3; written in-house, no
dependency, because every part is on the determinism-critical path):

- **The background is a function, not data.** Air above the surface level,
  soil below it out to the world boundary, and the glass of the slab are an
  analytic function of position (spec 01 steps 2 to 7). With no rock cap and
  no rock (X28) the function has only those layers; the study's rock-cap and
  rock-side layers are gone. Undisturbed soil and open air cost nothing at
  any resolution.
- **Only what differs from the background is stored, in 8x8x8 bricks of one
  bit per voxel** (air or solid): 64 bytes, one cache line. A 2-bit material
  plane (soil, loose spoil, fill, glass) is attached only to bricks that hold
  a solid other than the background's. Uniform bricks are tile flags with no
  payload. **Occupancy is the only geometric state** apart from a sparse list
  of voxels that are partly full or mixed (spec 01 step 13a), kept in the ledger, the
  state hash and every keyframe; every other geometric quantity is derived.
- **Directory: two levels, no hashing.** A dense top table over the world of
  64x64x64-voxel nodes, each a 512-entry table of indices into one brick
  pool. Two dependent loads per lookup, and no iteration-order question.
  Bricks sit in the pool in creation order (deterministic, and spatially
  coherent because digging is local); an optional once-a-sim-day re-pack in
  Morton order is allowed. Nothing finds work by iterating the directory.
  A hashed brick map is the fallback only if the world ever becomes
  unbounded.
- **The distance field is derived and never saved.** A narrow-band signed
  distance field, one `i8` per voxel in 1/8-voxel units, band at least
  1.2 mm, is held for every brick with air in it plus a one-brick halo of
  solid. It is computed lazily per brick from the bits by an exact integer
  separable distance transform (Felzenszwalb & Huttenlocher) and recomputed
  exactly in a small box after each edit. Being a pure function of
  occupancy, its caching, laziness and eviction cannot change a result. The
  band is kept at 1.2 mm although two questions reach further, because a wider
  one makes every edit several times dearer. The queen, whose beads stand 1.25 mm
  off, has a field of her own, 2.4 mm wide and worked out only for the bricks
  around her; what solid lies within `CONTACT_GAP` of a head bead (1.47 mm) is
  answered by reading the voxels, when a rule asks. The field is
  rebuilt on load (section 3.9). The field and the bits are separate pools:
  the hot loop never touches the bits, and the topology test never
  touches the field.
- **Surface fields are on their own sparse 1 mm grid** (section 3.4), not
  per voxel.
- **Memory, mature nest** (study section 3, built from measured counts on the
  synthetic nest; estimates): about 130 MB per run at 0.2 mm, 26 MB at
  0.5 mm, 14 MB at 1 mm; about 85 MB at 0.25 mm (our interpolation between
  the study's 0.2 and 0.5 mm counts, estimate). The distance field is most of
  it; persisted state is a small fraction. wasm32's 4 GB is ample and
  memory64 is not needed. Memory scales with wall area, so a nest of only
  narrow tunnels would need about twice as much; the budgets carry that
  factor-of-two margin.

### 3.2 Movement

- An ant is a body of real size (about 4 mm long) with a continuous position
  and orientation, held to the surface she walks on. She needs clearance: a
  gap narrower than her body is impassable.
- She walks on any surface in any orientation: floor, wall, ceiling.
- Geometry is read as a smooth surface reconstructed from the voxels, so
  walking does not stair-step at 0.25 mm.
- No hard collisions between ants in 2.0; crowding is sensed. Tunnel traffic
  with real bodies is a later, separately controlled change.
- **This is the largest engineering risk in the plan** and gets a throwaway
  prototype before anything depends on it (phase 1).

**The per-ant geometry queries** (voxel study section 4):

- **The surface is the derived distance field** (section 3.1). Distance and
  direction come from trilinear interpolation of the stored field and its
  analytic gradient: about 8 bytes read, usually from one brick. Querying the
  bits on demand instead was measured 15 to 40 times slower for what an ant
  needs.
- **Her up is the footprint normal:** the gradient averaged over a +-0.3 mm
  footprint (five samples), which halves normal noise (measured at 0.2 mm:
  95th percentile 8 to 15 degrees against 19 to 24 for one sample) and is
  closer to what six legs feel. Her pose is three beads of radius `BODY_R`
  0.47 mm (D56), each at standing height, head and gaster reached along the
  surface (spec 16 steps 3 to 7; X31). Clearance is the same field sampled at
  the beads. A heading is rotated from one normal to the next, never
  projected. A smoother reconstruction (constrained surface
  nets) is tried only if the walker fails its corner tests.
- **Antennae march along the surface.** `SENS_D` (4.5 mm) is longer than a
  tunnel is wide, so a straight-line point projected to the nearest surface
  can land in a neighbouring gallery through a 1 mm wall and read its trail.
  Antennal points are reached by marching along the surface in steps of at most
  0.5 mm (spec 16 step 16), the straight one going on from her head. Three steps of 1.5 mm read the gallery behind a
  1 mm wall 13% of the time (measured on a throwaway walker). A single
  projection is not allowed, because it would break locality through
  geometry.
- **Queries the study did not benchmark.** The study's per-ant kit (13 field
  samples, one contact lookup, one deposit) predates three decided senses:
  contact as the gap between body outlines (X27; results sorted by id before
  use), the open-sky read over the hemisphere about world up (X11, D53), and the
  passages-around-her query for junction-choice memory (spec 16 step 21, X29).
  The last two are taken once every `LOOK_EVERY` 2 mm of path (spec 16 step 19a,
  X40): a rule, not a cache. Their cost is in the table of step 5.5 below.
- **A resting ant is asleep** (spec 19 step 6a; X34). The time of her next
  event is drawn once and the tick loop skips her until then, or until something
  about herself changes. What she senses never wakes her: a rate that reads a sense is drawn
  at the most it can be, and what it is is asked when her event comes. That
  saves the contact and field work too, not only the geometry: skipping the
  geometry alone left a resting ant at about 70% of a walking one's cost
  (measured on the study's loop). As built a sleeping ant costs 0.9 ns a tick, and a nest half asleep
  half of one awake (step 5.7). Each walk remembers the brick its last sample was in, so
  most samples skip the directory.
  **No approximate cache:** re-using a pose after an edit nearby, or sampling
  geometry every k ticks, would be a model change and goes through the
  convergence study if ever wanted.
- **Cost, measured in Rust at step 5.0** (`experiments/bench-5.0/cloud.txt`, one thread of a
  shared cloud machine, on which figures move by a quarter from run to run). The study's
  ant took 13 samples; the ant of spec 16 takes 45, because she walks to her head, her
  gaster and three antennae.

  | One ant, one tick | 0.5 mm | 0.25 mm |
  |---|---|---|
  | The study's ant, 5,000 of them | 1.9 us | 2.6 us |
  | Spec 16, every walk the careful way | 19 to 23 us | 28 us |
  | Spec 16, careful only where it matters (its step 6c) | 4.4 to 5.7 us | 6.3 us |
  | The same, four walks at a time | 4.0 us | 4.3 us |
  | The same among 1,320 ants | 2.0 us | 3.3 us |

  Three things carry over to the engine. **The walks to head, gaster and antennae do not
  wait for each other**, so they run in the four lanes of a 128-bit register, with results
  equal to the plain code's bit for bit (tested). **Ants are kept in memory in the order
  they stand in the nest**, re-sorted every 100 ticks, and the contact grid stores cells
  that are neighbours along x side by side, so that nine look-ups serve for 27.
  **Contact is then the dearest part** in a crowded nest: 1.1 to 1.6 us of the 4.0.
  32-bit floats save nothing by themselves; the four lanes need them. Bounds checks
  cost less than the noise, so the engine is written in safe Rust apart from the lanes.
- **Cost of the engine itself, step 5.5** (`experiments/gates/5.5-senses.txt`; the same nest,
  crowd and machine, turn about with the benchmark):

  | One ant, one tick | 1,320 ants, 0.5 mm | 1,320, 0.25 mm | 5,000, 0.5 mm | 5,000, 0.25 mm |
  |---|---|---|---|---|
  | Walking, contact, antennae: the benchmark | 2.1 us | 2.6 us | 3.0 us | 3.8 us |
  | The same in the engine | 2.4 us | 3.4 us | 3.5 us | 4.1 us |
  | With marks laid and open sky | 3.7 us | 4.9 us | 4.8 us | 6.4 us |
  | One count of passages, 11 a second at most | 16 us | 59 us | 15 us | 65 us |

  Reading the field is what all of it is made of. Bricks therefore hold the first layer
  of their neighbours (nine to a side, 1.4 times the memory), so that the eight values
  around a place are always in one brick: walking went from 1.5 to 1.0 us.
  **Step 5.7** (`experiments/gates/5.7-world.txt`): awake, with
  marks, sky and acts and without behaviour, 4.0 us among 1,300 and 4.7 among 5,000 at 0.5 mm; half of them at
  rest, 2.0 and 2.4 for each ant there is. Contact is no longer worked out for everyone in every tick but when a
  rule asks, and for that a draw comes first. An ant takes 19,000 instructions a tick at
  nearly three a clock: this is arithmetic, most of it reading the field along her body and her
  antennae, and not waiting for memory. Two savings once listed here are not worth their code:
  her antennae in the lanes that her step leaves idle (at most 3 of 13 steps), and leaving them out
  where there is no mark (in a nest there is one everywhere). What would really help changes the model;
  see section 7, *If a gate fails*.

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
- Dropped pellets become loose spoil beside the ant and settle to an angle of
  repose by a local rule in which every move ends strictly lower, so it stops
  (spec 17 steps 2 and 9 to 11). What waits to settle is saved state.
- **Closures are allowed.** Spoil drops and settling are not tested, and fills
  have no body-clearance guard: nothing forbids narrowing or sealing a passage.
  An ant whose way is blocked by loose spoil or fill digs through it
  (obstruction digging, spec 07; loose material digs faster than undisturbed
  soil). Closures are logged with their duration (log column `closures`;
  OPEN-DECISIONS X6, D8; research note 18). The topology test refuses no
  edit; it survives only as an engine tool (below).
- The crater mound around the entrance is therefore emergent, and cannot
  saturate the way the v1.x per-cell cap did.
- Backfill takes real spoil, from wherever a pellet is found.

**Edits** (voxel study section 5):

- **One edit function; a pellet is executed voxel by voxel.** Rules speak in
  soil units; the engine executes a pellet as a sequence of single-voxel
  changes, the voxel nearest the edit's point first, ties by a counter-based
  draw, never scan order (spec 01 step 13a; the point is spec 07 step 9's).
  A 0.25 mm3 pellet is exactly 16 voxels at 0.25 mm and 2 at
  0.5 mm; at 1 mm it is a quarter of a voxel.
- **An integer volume ledger.** Volume is counted in integer units of
  1/64,000 mm3: a voxel is 1,000 units at 0.25 mm, 8,000 at 0.5 mm, 64,000
  at 1 mm, and a pellet 16,000. A dig removes exactly what the ant then
  carries. A voxel of loose spoil holds its volume's units divided by
  `SPOIL_BULK`, rounded once to a whole number; a voxel is solid while it is at
  least half full. Mass balance is exact at every resolution and bulking value
  (tried: residual 0; spec 17, *3D notes*).
- **The (6,26) simple-point test is an engine tool, not a guard.** Closures
  are allowed and dug through (X6 / D8), so nothing about connectivity is
  "guaranteed by construction" and no edit is refused for topology. The test
  (Bertrand & Malandain; 0.5 us measured in Node) is run on each voxel that a
  fill, a spoil drop or settling turns solid; a failure **flags that a
  closure may have begun** (spec 08 step 11), and the observer confirms it by
  a bounded local search, then a flood fill if the bound is hit (section 9).
  On digs the air-side half is never applied (it would forbid every
  anastomosis); the solid-side half can flag a dig that leaves a lump of soil
  attached to nothing. In 2.0 such a lump stays where it is and is counted (spec
  17 step 9); whether it should fall is decided before phase 3.
- **Edit rate on the decided clock** (estimates; the study's figures assumed
  `DAY_SECONDS` 14). A sim-day is 3,000 x 60 = 180,000 ticks, so edits per
  tick = colony pellets per sim-day / 180,000. An ant digging at the
  measured group rate (96 to 288 pellets per ant-day; D7) digs one pellet
  every 625 to 1,875 ticks. The study's mature nest (289 cm3, 1.16 million
  pellets) dug over about five sim-years is about 630 pellets per sim-day,
  **0.0035 digs per tick** on average. The ceiling, all 5,000 workers
  digging at the group rate at once, is **2.7 to 8 digs per tick**. Each dug
  pellet is also dropped, perhaps picked up again (relay, backfill) and
  settled, so total edits are a small multiple of digs (estimate 2 to 4
  times). Settling adds to that what heaps make of it: among heaps of some thousands of
  pellets 175 moves a drop at 0.25 mm, 14 at 0.5 and 2 at 1 mm (step 5.6; a small
  cone, the figure here before, takes 34, 5 and 1). Idle ants on
  spoil may add more than all digging (spec 17, *3D notes*). At 0.25 mm an edit with its exact field update costs an estimated
  0.05 to 0.15 ms in Rust (the study's 0.1 to 0.3 ms at 0.2 mm scaled by
  voxel count); 20 to 40 us at 0.5 mm. **Measured in step 5.6, with everything that hangs on it**
  (finding the voxels, the field, the marks, settling, who stands near): 0.5 ms for each pellet
  put down or picked up at 0.25 mm and 0.2 at 0.5, three to ten times the estimate. The average is still negligible. At
  the ceiling, measured in step 5.7 among 5,000 ants, edits take a tenth of a tick at 0.5 mm and a third at 0.25, after what
  slides with nobody near was made to update the field together at the end of the tick (half, before). The
  study's edit-rate risk (tens of pellets per tick at real dig rates) came
  from squeezing real digging into 14 s per sim-day and is gone with the
  clock. What remains is that edits run in the serial apply phase
  (section 3.7), which may cap the threading gain (D7).

### 3.4 Fields

- Trail pheromone and home-range marking are stored on surfaces, sparsely, at
  their own resolution (`FIELD_RES` about 1 mm, a parameter), coarser than
  the geometry.
- Long-term occupancy (the slow signal that drives backfill), the use mark
  and dig age are **surface fields on the same grid, not per-voxel fields**
  (voxel study 3): spec 07 already defines them on surface patches, and per
  voxel they would multiply memory for no resolved quantity.
- Storage: a sparse grid of 4x4x4 bricks of `u32` whole steps of 10^-6 per mm2
  at `FIELD_RES`, separate from the geometry. Field values are integers, so a
  deposit sums to the same value in any order (section 3.7). Fields are
  created and destroyed with the surface they sit on (spec 01 step 14).
- Evaporation and decay are scheduled passes every 60 motion-seconds, or every
  twentieth of a mark's decay time if that is shorter, rounded
  without bias, never per-tick multipliers hidden in a rule. The use mark is
  counted in whole ant-ticks and folded in once a sim-day (spec 04 step 1a;
  X33). 16-bit values were 1.04 to 100 times too strong at the trail's
  threshold and lost the use mark altogether. Four marks on all of a
  mature nest take 29 MB and 0.03 s a pass (measured, step 5.4; the
  arithmetic said 3.5 MB, but bricks are mostly not surface, and curved
  surfaces have 1.5 elements to the mm2). A pass visits only field bricks, never the geometry.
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
- Each ant is awake or asleep; an asleep one carries the time of her next event
  (section 3.7).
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
  the ant's own memory. One more field, the season temperature `T_season`, is
  there for the dormancy clocks of specs 12 and 13 only, and a lint refuses any
  other reader (D20). Nothing else exists to be read.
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
- All transcendental maths goes through one pure-Rust maths library (`libm`),
  so native and browser builds agree bit for bit and a run recorded on the
  desktop replays in the browser.

**Determinism rules** (voxel study section 7). WebAssembly confines
nondeterminism to a short list (NaN bit patterns, relaxed SIMD, shared-memory
races, resource exhaustion, host calls); ordinary IEEE arithmetic is
deterministic. So:

- **No iterated hash map** anywhere in `formica-core` or `formica-rules`.
  `std` `HashMap` is randomly seeded, and the fast `FxHasher` uses different
  constants on 32- and 64-bit targets, so even a fixed-seed map iterates
  differently in wasm32 and on x86-64. The voxel store has no hash at all;
  the contact grid's hash is used only for lookup, and its results are
  sorted by id before use. Lint enforces it.
- **No FMA (`mul_add`) and no relaxed SIMD** in the model, including in
  dependencies; never store or branch on a NaN (section 9, numerics).
- **Integers for the world:** occupancy, materials, the volume ledger, field
  values (`u32` steps) and the distance field (from integer
  squared distances). Integer sums are associative, so a parallel deposit
  gives the same answer in any order. Ant pose may be `f64` under the rules
  above; a fixed-point pose is the fallback if the native-against-wasm hash
  test ever fails on a float.
- **Pool order** is creation order, deterministic given deterministic
  edits. Any pass over bricks (decay, statistics) is order-independent
  (integer operations) or visits in coordinate order.
- **Two-phase ticks:** a parallel, read-only sense-and-decide phase; then a
  serial apply phase for every write to shared state (edits, field deposits, pickups,
  transfers). Moves and deposits come first and their order makes no difference;
  those who edit then do so one after another in an order drawn anew each tick
  (X41; ids follow age, so by id the oldest would win every dispute). With
  counter-based random numbers this gives identical results at any thread count.
- **Sleeping ants.** The time of a resting ant's next event is drawn when she
  begins to rest and again when a rate may have changed (spec 19 step 6a), or
  at the most it can be if nothing could tell her. It
  is saved state and part of the one state hash; there is no second mode that
  rolls every tick.
- **Derived caches** (the distance field) are pure functions of state; nothing
  approximate is cached (section 3.2).
- **CI from the first commit:** a state hash (occupancy bits, ledger, the bit
  patterns of ant poses, field values) every N ticks, compared between the
  native build and wasm32 under Node or a headless browser, and between 1, 4
  and 8 threads.
- **The model stays on the CPU.** WGSL float arithmetic is not required to be
  correctly rounded, and the hot loop is branchy per-ant code. The GPU is
  used for rendering and for observer work whose output never feeds the
  model (flood fills, thickness maps, casts), in integer arithmetic.

### 3.8 Time

- Fixed motion tick, `MOTION_DT` 1/60 motion-second, declared and tested at
  1/30 (every run time is proportional to it). Development in sim-days. The compression between them,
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
- **Speed, measured in part.** The engine's ant, awake, among 1,300 at 0.5 mm, takes 1.04 to
  1.10 times what Node takes for the study's simpler ant on the same machine
  (step 5.7). The study timed that one on the workstation at 1.59 us. With a quarter
  to a third taken off for behaviour that makes 0.38 to 0.45 million worker-ticks per
  second on one thread, and 3.7 to 4.4 million for sixteen runs at once. It stays an
  estimate until the gates have run on the workstation. Ants asleep are not counted: with
  half of them at rest it is 1.9 times as fast.
- **What that means** (estimates). A sim-day is 180,000 ticks and a 15-year lifetime
  about 1.2 billion.

  | Peak of the colony | One lifetime, alone | One lifetime beside 15 others | All targets (`spec/targets.md` 1.11) |
  |---|---|---|---|
  | 1,320, what the food supports (Q1) | 12 to 14 days | 19 to 23 days | 109 to 130 days |
  | 5,000 | 44 to 52 days | 72 to 86 days | 390 to 464 days |

  So ensembles are run at the size the food gives, one thread per run, and one
  colony of 5,000 is run once, to show that it works. If step 5.10 finds that a tick
  of 1/30 changes nothing, every figure halves.
- **Real-time viewing** (60 ticks/s, one motion-second per second) stays
  comfortable natively and in the browser; but at real-time motion a sim-day
  is 50 minutes, so seasons and lifetimes are watched from recordings
  (section 3.9), not live.
- Timeouts are stated in the clock they belong to. v1.x mixed fixed-second
  timeouts with thermally scaled speed; here each timeout declares whether it
  scales with temperature.

### 3.9 Recording

- Snapshots at a configurable interval plus deterministic replay give any
  moment of any run.
- **Keyframes** (voxel study section 9) hold the persisted state only:
  occupancy bricks with their coordinates (sorted by coordinate,
  bit-packed), the material plane, the volume ledger, the surface fields and
  the ants. **Never the distance field**, which is rebuilt on load (by the
  separable transform: 1 to 3 s on one thread at 0.2 mm, under 0.5 s on
  eight, estimate; less at 0.25 mm), or lazily as ants arrive. Compressed
  with zstd level 3 (`zstd` natively; `ruzstd` or `lz4_flex`, pure Rust, in
  the browser). Measured occupancy alone: 2.0 MB at 0.2 mm, 0.33 MB at
  0.5 mm; a whole keyframe is about 5 MB at 0.2 mm and 3 MB at 0.5 mm, about
  4 to 5 MB at 0.25 mm (estimates; fields dominate at coarse resolution).
- **Deltas** only save re-simulation when scrubbing, since replay is
  deterministic: an action log (tick, ant id, site, voxel count; about
  16 bytes per edit, so its size follows the dig rate), or dirty bricks
  since the last keyframe, zstd-compressed.
- **Keyframe interval on the decided clock** (estimates). The study's policy
  (every 5 sim-days for watched runs, a scrub of 13 to 25 s) assumed 14 s per
  sim-day. At 3,000 s, 5 sim-days is 900,000 ticks, 40 to 90 minutes of
  replay on one thread at full population. Scrub latency is the interval
  times 180,000 ticks divided by ticks/s; storage is keyframe size times
  keyframes per run. At 0.25 mm, a keyframe every sim-day is about 5,500 per
  15-year watched lifetime, 22 to 27 GB, with scrubs of up to 8 to 18 minutes
  on one thread (2 to 4 on eight); every 0.1 sim-day is ten times the
  storage and a tenth of the wait. So the interval is a lab setting:
  watched runs keep dense keyframes over windows of interest and sparse ones
  elsewhere; ensembles keep statistics, not states (a keyframe every 100
  sim-days, or none). Phase 1 gate 4 sets the defaults.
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
8. Backfilling and closures (formerly "and the topological safety test";
   closures are allowed, X6 / D8)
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
Reordered on 2026-12-22 (review plan, stage 5; the step numbers are its). Measuring comes
first; ids, ticks and random numbers come before the big world that needs them; the
marks come before the speed gate that counts them; every gate tests only what is
already built. All timings are Rust, native, one thread unless stated, on the
workstation with nothing else running.

| Step | Build | Gates |
|---|---|---|
| **5.0** | Rust workspace. The study's nest generator ported. The per-ant loop in Rust and in Node on the same nest; try 32-bit floats, ants sorted by position, a better contact search | None: it reports Node ÷ Rust and where the time goes. Its numbers go into `spec/checks/budget.toml` |
| **5.1** | Store and edits (section 3.3): background, directory, bricks, four solids, `dig`, `fill`, `drop`, `move`, remainders, the integer ledger, the (6,26) simple-point test as the closure flag. The repository layout of section 5, `CLAUDE.md` rewritten for it, the v1.x builds moved to `controls/` with their hash check | 1.1 on 3^3 cases, 1.2, 1.3a, 1.4, 1.5a |
| **5.2** | Distance field and the three-bead walker (spec 16), slowing on slopes: the movement prototype | 1.3b, 2.1, 2.2, 2.3, 2.5, 2.6 |
| **5.3** | Stable ids, counter-based random numbers, the two-phase tick, the rest schedule, the state hash; native against wasm32 in CI from here on | 2.7, 3.3 |
| **5.4** | Surface marks and scheduled decay (section 3.4) | 4.1 |
| **5.5** | Senses with a radius check, contact, open sky, passages around her; actions with conflict resolution in the serial phase | 2.4 |
| **5.6** | Loose spoil: drops by hazard, settling (section 3.3) | 1.5b |
| **5.7** | The 5,000-ant world: walking, digging and dropping at random | 3.1, 3.1b, 3.2, 3.4 |
| **5.8** | Snapshots and replay (section 3.9) | 4 |
| **5.9** | Sixteen runs at once | 5 |
| **5.10** | Convergence pilot at 1, 0.5 and 0.25 mm, and at ticks of 1/60 and 1/30 s | 6 |
| **5.11** | Thermal module, clocks as types, soil wave (on by default), season | 7 |
| **5.12** | The slab: the closure flag against v1.x's 2D rule on generated cases (spec 08, *3D notes*). Closures are allowed, so it forbids no sealing of a passage | 1.1 on spec 08's slab cases (a) to (c) |

**Phase-1 gates** (restated for the 0.25 mm ladder, D57, and the 3,000 s clock, D7; a gate
counted in ticks does not depend on the clock):

| Gate | Measured | Pass |
|---|---|---|
| 1.1 | Simple-point test against a brute-force component count on 10^6 random 3^3 neighbourhoods; at 5.12 the slab cases | zero disagreements |
| 1.2 | Memory of the synthetic nest at 0.25 mm: bits, directory, metadata | under 40 MB (the study's 0.2 mm limit, kept) |
| 1.3a, 1.3b | One pellet dug and filled at 0.25 mm: the edit alone, then with the exact field update | a reported, b under 0.2 ms mean (the study's 0.3 ms at 0.2 mm, scaled by voxel count) |
| 1.4 | Full flood fill of the nest at 0.25 mm | under 0.3 s (the study's 0.5 s at 0.2 mm, scaled) |
| 1.5a, 1.5b | Ledger after 10^5 random digs, fills and drops at each resolution, at a bulk factor of 1.0 and of 1.3; then 10^5 drops with settling | soil residual exactly zero; settling always stops and nothing hangs in the air |
| 2.1 | Distance and footprint-normal accuracy on the tunnel, chamber and slab cases at 0.25 mm | distance p95 under 0.09 mm (a fifth of `BODY_R`); normal p95 under 15 degrees |
| 2.2 | Spec 16's acceptance, T-1-01 to T-1-06 | as those targets say: occupancy within 5% of area on 95% of patches; in a 0.5 or 0.7 mm tunnel never, in a wide one always; she turns a corner, reverses in a dead end and leaves the founding chamber |
| 2.3 | Antennal march in 0.5 mm steps on two parallel tunnels 1 mm apart | no sample read across the wall |
| 2.4 | Cost per walking ant-tick at 0.25 mm, each part reported apart: geometry, antennae, contact gap, open sky, passages | full kit within 20% of what 5.0 measured on the same machine (cloud: 2.0 us among 1,320 ants at 0.5 mm, 3.3 us at 0.25 mm) |
| 2.5 | Coarse walking field (0.5 mm samples from 0.25 mm bits) | report accuracy and cost; adopt if within 2.1 |
| 2.6 | The four tests of the pose rule (spec 16) | none fails |
| 2.7 | Rest schedule (spec 19 step 6a) against rolls every tick, contacts changing | same distribution of time to leave and of the kind of event, p above 0.01 on 10^5 rests; cost of a sleeping ant reported |
| 3.1 | One thread, 0.5 mm, everyone awake, before behaviour | at least 1.0 million worker-ticks per second: 200 ticks/s at 5,000 ants, 770 at 1,300. Aim 1.5 million |
| 3.1b | The same with half the ants resting | at least 1.7 million. Aim 2.5 million |
| 3.2 | The same in Chrome, wasm32, one Web Worker | reported against 3.1; at least 0.6 million |
| 3.3 | State hash every 100 ticks over 200,000 ticks, just over one sim-day | identical native and wasm32, and at 1, 4 and 8 threads |
| 3.4 | 8 threads against one on a single run, at the average and at the ceiling edit rate, and with 500 idle ants shifting spoil | at least 4 times |
| 4 | Keyframe at 0.25 mm | under 6 MB, written in under 50 ms; load plus field rebuild under 2 s on 8 threads; replay from a keyframe reproduces the hash; scrub latency reported per keyframe interval |
| 4.1 | Marks: a trail nobody walks ends; one laid at the measured rate holds (walked again just before the measured lifetime of 47 minutes would have ended it, step 5.4); decay in one pass equals decay in many | the tests of spec 04 |
| 5 | Sixteen runs together at 0.5 mm | at least 9.75 million worker-ticks per second before behaviour, which leaves the budget's 6.5 with it. Aim 12.5. 0.25 mm and the L3 effect reported |
| 6 | Speed, turning, coverage and encounter rate at 1, 0.5 and 0.25 mm, and at 1/60 and 1/30 s, same seed | reported against spec 16. If walking, contact and digging agree within T-1-02's band, 1/30 becomes the tick of ensembles |
| 7 | Temperature by depth and day | the review's depth table (`evidence/scripts/C-depth.py`) within 0.1 °C |

**If a gate fails.** 3.1, 3.1b or 5: the budget of `spec/targets.md` 1.11 is made again
from the measured figures and goes back to the owner before phase 2; the size of the
colony moves before the number of seeds. 2.1: a constrained surface-net walking surface
before a mesh. **2.1 as measured in step 5.2** (`experiments/gates/5.2-walk.txt`):
missed by a little on distance, 0.090 to 0.093 mm where she stands and 0.101 in a
1.7 mm tunnel, where the angle misses too, at 15.9 degrees. The field is as good as
the study's on the study's own shapes; the gate was set without room above it. Of
the error 0.05 to 0.07 mm is a constant: the field reads short near a wall that is
not along the grid, and `CLEAR_TOL` covers that. Every ant passes the movement
tests, so no surface net is built (section 3.2: only if the walker fails its corner
tests); the owner can decide otherwise. **2.4 as measured in step 5.5**
(`experiments/gates/5.5-senses.txt`): missed. For the parts the benchmark also has, the
engine is 7 to 30% dearer. With what the benchmark left out, laying marks and open sky, it is
57 to 90% dearer. **3.1 will not be reached as things stand:** 4.8 us is 0.21 million
worker-ticks per second on the cloud machine, and the benchmark itself gave 0.33 there,
against the 1.0 asked of a workstation that ran the study's loop 1.2 times as fast. What
speaks for the budget is that it counts no saving for ants asleep.
**3.1, 3.1b, 3.2 and 3.4 as measured in step 5.7** (`experiments/gates/5.7-world.txt`; a cloud
machine with 4 cores; for the workstation the figures are worked out through the study's loop
in Node, 1.59 us there and 3.66 here in the same session):

| Gate | Here | Workstation, estimated | Asked |
|---|---|---|---|
| 3.1, 5,000 awake | 0.21 million | 0.49 | 1.0: missed |
| the same with 1,300 | 0.25 | 0.57 to 0.60 | |
| 3.1b, half at rest, 5,000 | 0.41 | 0.94 | 1.7: missed |
| the same with 1,300 | 0.49 | 1.1 | |
| 3.2, 5,000 awake, Chrome | 0.18 to 0.19 | 0.42 | 0.6: missed |
| 3.4, 8 threads: average digging; 500 idle on spoil | 4 threads 2.4 to 2.9 times | at most 4.2 to 4.7 | 4: to be seen there |
| 3.4, at the ceiling | 4 threads 2.6 (0.5 mm) and 1.8 (0.25 mm) | at most 3.7 and 2.5 | 4: missed |

"At most" is what the undivided second phase leaves. 3.4 matters for one large run or one that is watched;
ensembles use a thread for each run, and no colony digs at the ceiling for long. So region-parallel edits are
not built now. **The budget is made again: 109 to 130 days for all targets at 1,320, where 54 to 88 were accepted.
It goes back to the owner before phase 2.** The ways out, of which several can be taken:
(a) a tick of 1/30 s for ensembles, which halves everything; step 5.10 measures whether it changes how
they walk, meet and dig. (b) Count ants asleep: half at rest makes it 57 to 68 days. How many rest is a result of
the rules, first seen in phase 3b. (c) Antennae read once for every mm of path, the size of a mark's element, and not
in every tick: about a fifth less, but a change of rule, to be tried with trail following in 3e. (d) A
smaller colony. The number of seeds goes last. Recommended: decide after step 5.10, with (a) and (b) in hand; phase 1 needs none of it. 1.3b: lazy invalidation (re-compute field bricks on first query) before
anything else. 3.4, because of the serial apply phase: region-parallel edits in a
fixed order (D7). 2.7: back to rolls every tick, with the cost entered in the budget.

Exit: a world of ants doing a random walk, digging at random and piling spoil,
replays identically natively and in the browser, conserves mass exactly in
the ledger, and passes every gate above.

### Phase 2 — Lab (L)
1. Run manifest and Parquet output.
2. Experiment files: arms, seeds, rule variants; matched controls by
   construction.
3. Parallel runner.
4. Budgets and invariants (section 9).
5. Report generator; the `summarise-runs.py` flags ported.
6. Equivalence tests: "no effect" means an interval inside a band (`spec/targets.md` 1.7).
7. The runner prints what an experiment will cost before it starts, and asks above a set
   limit.
8. A control arm can start from a saved colony, with the branch in its manifest.
9. Reports count each rule's firings against its preconditions, and time and dwell per
   state **and per place** (inside, covered, open sky).

Exit: one command runs an experiment file and produces a report with every
invariant evaluated.

### Phase 3 — Behaviour, in the volume (XL)
Built from the spec in dependency order, in the full 3D nest. Before a step's code starts,
the repairs the review plan lists for it (its stage 7) are made in the spec, and
`spec/checks/` passes with the step's known gaps closed. Each step ships with its
control variants, its fire counters, and for every rule a small fixture in which it
**must** fire, run before any colony.

| Step | Subsystem | Primary target that decides it | Repairs first |
|---|---|---|---|
| 3a | Founding queen and her stores, one currency, brood development, larval hunger and begging, the sand-glass, chilling, halt and wake states (all of these are needed for a founding that works) | T-3a-04: a first cohort of at least 8 at 20 and at 24 °C | 7a |
| 3b | Trophallaxis, crop and fat | T-3b-01: unloading tracks hunger, and with a shared store it does not | 7b |
| 3c | Foraging, trails, memory, environment, worker states | T-3c-01, T-3c-06: trails form and last only while used; experience straightens the way home | 7c |
| 3d | Larval demand and fetch | T-3d-01, T-3d-05: protein trips follow the larvae's begging; scarcity stalls brood before it kills | 7d |
| 3e | Excavation and spoil | T-3e-03, T-3e-04, T-3e-06: a group digs, slows and stops, starts again with more ants, and branches | 7e |
| 3f | Backfilling | none; checks T-3f-03 and T-3f-06 | 7f |
| 3g | Brood sorting, clustering, retinue | T-3g-01, T-3b-06: shells by stage where the type-blind control has none; the queen is fed by contact alone | 7g |
| 3h | Overwintering, larval diapause in depth, worker fat | T-3h-08: at least half of a halted cohort lives through winter, and wakes by depth. That the clock itself works is a check, because its length is a parameter (X36) | 7h |
| 3i | Senescence and death | T-3h-12: a colony lives through years of 365 and 250 days | 7i |

Steps 3b to 3d have no colony of their own yet; they run in a declared fixture of 150
workers in a generated nest. From 3e the colony is run, with every rule built by then.

Exit: section 8 passes. This is **release 2.0: the 3D nest**.

### Phase 4 — Viewer (XL, parallel with phase 3 from the end of phase 1)
Section 10. Exit: every displayed value is verified against model state by an
automated test, and a recorded run can be scrubbed end to end.

### Phase 5 — The lifetime experiments (M)
The work the project owes, on the new engine: the warm versus seasonal
lifetime pair as an ensemble, and sweeps of the declared free parameters.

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

**`spec/targets.md` is the authority**, frozen on 2026-12-22. Fifteen of its targets decide
steps and releases; the rest are checks that must hold, or are reported with their
interval. Each of the fifteen names a trivial model that must fail it, and that is
run (`spec/checks/trivial.py`). The table below is the plan's original summary, kept
for orientation; where it differs, `spec/targets.md` and `spec/OPEN-DECISIONS.md` win.
Every comparison with v1.9.2 runs the OFF arm (X9).

| Result (Field Manual section 8) | v1.x value | Expectation in v2 |
|---|---|---|
| Brood ordering by stage | egg 34.8, pupa 65.9, larva 70.3; control 5.5 | Same ordering, as shells; control collapses. Radii not expected to match |
| Dormancy interval under rescaled years | 196.0 days, spread 0 | Same, by construction: a check, not a result |
| Thermal-gate control | onset temperature holds, interval slides | Same, as a rule variant |
| Entrainment failure | below about 300 days | Same boundary: a check on a queen alone |
| Active fraction where entrained | sits on 195/year | Same |
| Gallery connectivity | never broken | Not a target: closures are allowed and dug through (OPEN-DECISIONS X6). Closures and their durations are reported |
| Brood budget | closes exactly | Closes exactly, plus sugar, protein and soil budgets |
| Cells per ant, early | 2.5 to 3.6 | Volume tracks population. The number itself will differ in 3D; the slab diagnostic should land in the v1.x band |
| Cells per ant, late | ratchets to 86 | **Must not reproduce.** Open defect |
| Spoil haulers | 37.7% of worker time in haul state over the colony's life, 45.5% after the peak, 73.6% in the worst 100-day window (12 seeds); post-peak it is stuck haulers, about 259 sim-days per pellet (OPEN-DECISIONS D31) | **Must not reproduce** |
| Cold-season foragers at the mouth | about half the colony | **Must not reproduce** |
| Population level | seed and bug dependent | Not a target. Reported, compared, explained |

### The slab as a diagnostic
Because behaviour is built directly in the volume, v1.9.2 is not a release
gate: a 3D result cannot be compared number for number with a 2D one. The slab
configuration is therefore run after steps 3e, 3g and 3i, with the same
rules and no tuning, as a tripwire. If a dimension-independent result (brood
ordering, budgets, unloading) fails in the slab, the rule is wrong, not
the geometry. Tuning to make the slab pass is not allowed; the volume is the
product.

### Resolution convergence
The fixtures of each phase 3 step are run at 1, 0.5 and 0.25 mm on matched seeds, and the
whole colony once, after 3i (OPEN-DECISIONS D57; a factor-of-two ladder, so each step halves the voxel and results can be
extrapolated). A result that changes between 0.5 and 0.25 mm is
resolution-dependent, is reported as such, and is run at 0.25 mm; a result
that does not is run at 0.5 mm in ensembles. Watched runs and architecture
runs are at 0.25 mm. This is what keeps lifetime ensembles affordable.

What each architecture measurement needs (voxel study section 6, estimates):

| Quantity | Target | Needs | Why |
|---|---|---|---|
| Void per worker | 0.04 to 0.08 cm3 | any level | the volume ledger is exact |
| Depth distribution | top 0.3 m, shafts to 0.7 m | 1 mm | centimetre-scale |
| Chamber thickness | 4.4 to 7.6 mm | 0.5 mm | largest inscribed sphere on the field, sub-voxel |
| Tunnel width | 1.7 to 3.7 mm | 0.5 mm to compare with CT; 0.25 mm to claim it emerges | at 0.5 mm whether a body fits a narrow tunnel is noisy (section 3.1) |
| Topology (branching, loops) | dendritic, anastomosing | 0.5 mm | tunnels at least 3 voxels across |

So ensembles at 0.5 mm with the exact ledger and field-based thickness
measure all four architecture targets; a matched subset at 0.25 mm shows that
tunnel width and clearance-limited behaviour converge.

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

- **Budgets:** brood, sugar, protein, soil mass, ant count. Soil closes
  exactly, in the integer volume ledger (section 3.3).
- **Solidity:** no ant or item is ever inside solid.
- **Closures:** every closure of a passage (by a drop, settling or a fill) is
  logged with its duration (`closures`); closures are allowed, not failures.
  Detection: the engine's simple-point flag (section 3.3) marks where a
  closure may have begun; the observer confirms it with a bounded search
  between the flagged voxel's open neighbours, escalating to a full flood
  fill from the entrances if the bound is hit, and runs a full flood fill at
  every keyframe and at run end. A full fill is about 0.1 to 0.3 s at 0.2 mm
  in Rust (estimate; 1.38 s measured in Node), less at 0.25 mm; against 8 to
  18 minutes per sim-day it can also run periodically, every 1,800 ticks
  (30 motion-seconds) for a few percent of run time, which sets the time
  resolution of closure durations (estimate). This replaces the study's
  "connectivity guaranteed by construction" (section 15).
- **Entrances:** the number of openings to the surface is counted
  (`entrances`); extra entrances are kept, never prevented.
- **Soil bounds:** any dig reaching the floor or sides of the 1 m soil block
  is logged.
- **State health:** time-averaged occupancy per state; dwell distribution
  per state; flags on declared limits.
- **Rule health:** fire count per rule against precondition count.
- **Locality:** maximum radius used per sense.
- **Numerics:** no non-finite value, no negative store.
- **Replay:** a sampled run re-executed from its manifest matches, by the
  state hash of section 3.7.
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
- **Terrain is ray-marched from the bit bricks, not meshed** (voxel study
  section 10). The occupancy bricks and the directory are uploaded and
  marched on the GPU (a DDA over the 64^3 nodes, then the 8^3 bricks, then
  voxels), with normals from a smoothed occupancy gradient in the shader. At
  0.25 mm the bits are a few MB, well inside WebGPU's guaranteed buffer
  limits; an edit uploads a few 64-byte bricks. Meshing every dirty region
  (about 11 million triangles at 0.2 mm, estimate) would be heavy for
  integrated GPUs in a browser.
- Views: classic cross-section (orthographic, slab), top-down arena, free
  orbit, follow an ant, cutaway with a movable slice plane, and a cast view
  that renders the excavated space as a solid. **Cutaway, slice and cast are
  modes of the one ray marcher:** a clip plane; a 2D lookup into the same
  bricks; the same march with air and solid swapped.
- **Meshing is for export only:** casts to STL for comparison with real
  casts, by surface nets (`fast-surface-nets`).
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
  copying; elsewhere it falls back to transferred copies: dirty bricks at
  64 bytes each, well under a KB per tick at the average edit rate and tens
  of KB at most at the ceiling (estimate).
- Lifetimes and seasons are watched from recordings (keyframes plus replay,
  section 3.9); live runs are watched at motion speed.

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
| Browser build | wasm-bindgen, wasm32 (no memory64), single-threaded first (section 13) |
| Voxel store, distance field, edit function | written in-house, no dependency (determinism-critical; design copied from OpenVDB, not linked) |
| Maths | `libm` for every transcendental |
| Snapshot compression | `zstd` natively; `ruzstd` or `lz4_flex` in the browser |
| Mesh export | `fast-surface-nets` |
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
  (model isolation, bare literals, temperature arithmetic, iterated hash
  maps, FMA and relaxed SIMD in model crates), a short seeded run with all
  invariants, native-versus-browser replay equality by state hash every N
  ticks (and at 1, 4 and 8 threads; section 3.7), and the frozen-control hash
  check that v1.x never automated.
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

**The browser** (voxel study section 8):

- **wasm32, not memory64.** A mature nest needs about 85 MB at 0.25 mm
  (estimate, section 3.1); wasm32's 4 GB leaves room for a nest tens of
  times larger. Memory64 is slower, capped at 16 GB by the JS API, missing in
  Safari and not a stable Rust target.
- **Single-threaded first.** Wasm threads need `SharedArrayBuffer`, which
  needs the page to be cross-origin isolated (`Cross-Origin-Opener-Policy:
  same-origin`, `Cross-Origin-Embedder-Policy: require-corp`). GitHub Pages
  cannot set headers (`coi-serviceworker` can, at the cost of one reload),
  and `wasm-bindgen-rayon` needs nightly Rust with `build-std`. Threads are
  an optional fast path; the single-threaded build stays first-class.
- **What fits:** Chrome runs the engine at 81 to 93% of native speed (step 5.7), so 0.4 to 0.5 million
  worker-ticks per second in one Web Worker of the workstation before behaviour (an estimate): a colony of 1,300 at
  about 370 ticks/s, 6 times real motion
  time, and one of 5,000 at 85, 1.4 times real time and 35 minutes per sim-day; twice that with half of them asleep. Lifetime runs belong on the desktop; the browser plays recorded
  runs and runs live colonies interactively.

---

## 14. Risks

| Risk | Consequence | Mitigation |
|---|---|---|
| Surface movement in 3D is harder than it looks | Phase 1 stalls, and everything waits on it | Prototype first, before any other engine work. Normal noise from binary voxels is acceptable only with the footprint average (measured); corners, thin walls and ceilings are untested. Gates 2.1 and 2.2; constrained surface nets as the fallback |
| Antennal samples cross walls | `SENS_D` 4.5 mm is longer than a tunnel is wide; a projected sample can read a neighbouring gallery's trail through a 1 mm wall, breaking locality through geometry | Antennae march along the surface, never project (section 3.2); gate 2.3 |
| Queries the study did not benchmark | Measured in step 5.5 (section 3.2): open sky adds 0.2 to 0.8 us a tick; counting passages 1.3 to 12 us for an ant that asks at every look | One look every 2 mm of path (X40); passages only for rules that need them; included in gate 3.1 |
| The engine is slower than planned for | **It is,** by a third to a half: gates 3.1, 3.1b and 3.2 are missed on every estimate (section 7), and all targets take 109 to 130 days where 54 to 88 were accepted. What behaviour adds is still a guess; a nest half asleep runs 1.9 times as fast | The gates run on the workstation; the owner decides before phase 2 between the ways out in section 7. Step 5.10 tells whether a tick of 1/30 s, which halves everything, may be used |
| The target list costs more than the machine has | 109 to 130 days for all targets at a peak of 1,320, and any fault found late repeats the last steps | `spec/checks/budget.py` holds the sum and runs on every push; the runner prints the cost before it starts; fixtures of 150 ants stand in for colonies up to 3d; controls on 6 seeds |
| Replacing global reads changes behaviour | v1.x results do not reappear | Section 8 attributes every difference; controls as variants |
| A lesson lives only in v1.x code | An old bug returns | Lessons list in phase 0; reference ensemble; frozen build to consult |
| Research overturns a proposed direction in section 4 | Spec rework | It has happened before and is the point of doing research first |
| 0.25 mm geometry costs too much | Watched and architecture runs become slow; ensembles at the finest level impractical. What fine resolution costs is edits, flood fills, snapshots and L3 residency, not the per-ant loop (within 23% of 1 mm, measured) | The 1 / 0.5 / 0.25 mm ladder with ensembles at 0.5 mm (D57); sparse storage with an analytic background; resting ants asleep (X34); intra-run parallelism; gates 1.3, 3.1 and 5. Memory is not the limit: about 85 MB per run at 0.25 mm (estimate), and wasm32 holds tens of times that |
| Edit rate | At the ceiling (most of a mature colony digging at the measured group rate) edits approach the hot loop's cost, and they run in the serial apply phase, which can cap the threading gain D7's run times assume | On the 3,000 s clock the average is about 0.0035 digs per tick (section 3.3), so the study's risk of tens of edits per tick is gone, but one costs 0.2 ms at 0.5 mm and 0.5 at 0.25 with all that hangs on it (step 5.6), and a slide in a big heap thousands of moves; gate 3.4 is measured at the ceiling rate; region-parallel edits in a fixed order if it fails; a dig duration (spec 07) lowers the peak further |
| Native against browser replay | A recorded run does not replay in the browser; found late, it invalidates recordings | The determinism rules of section 3.7 (no iterated hash map, `FxHasher` differs between wasm32 and x86-64; no FMA or relaxed SIMD in any dependency; `libm`; integer world) and the state-hash CI test from the first commit |
| Closure detection misses or mis-times closures | Closure durations, the main new readout of X6, are wrong | Local simple-point flag on every voxel turned solid, bounded search, full flood fill at keyframes and periodically (section 9); flag against flood fill compared on generated nests in phase 1 (step 5.12) |
| Browser threads | Cross-origin isolation and nightly Rust are needed for wasm threads | Ship single-threaded; threads an optional fast path (section 13) |
| The synthetic nest behind every memory figure | Memory scales with wall area; a nest of only narrow tunnels has about twice the area per volume of the 40/60 tunnel-to-chamber mix assumed | Budgets carry a factor-of-two margin; gate 1.2 is re-measured on the first real nests |
| Snapshot volume for watched lifetimes | On the 3,000 s clock a lifetime is about 1 billion ticks; a keyframe every sim-day is 22 to 27 GB per watched lifetime at 0.25 mm, and scrubs between keyframes take minutes (estimates, section 3.9) | Keyframe interval as a lab setting, dense only over windows of interest; ensembles keep statistics, not states; gate 4 |
| Building straight in the volume removes the v1.9.2 comparison as a gate | A rebuild error and a genuine 3D effect look the same | The slab diagnostic in section 8; controls as rule variants; nest-architecture targets set from literature in phase 0 |
| A long build before anything is visible | Loss of momentum | The viewer starts at the end of phase 1 on a random-walk world |
| Tuning until targets pass | False validation | Targets and tolerances fixed in the spec beforehand |
| `DAY_SECONDS` 3,000 makes runs long | At a peak of 1,320 a lifetime takes 8 to 13 days beside 15 others, and the four lifetime arms 18 to 30 days (estimates, section 3.8) | Two-phase threading with identical results at any thread count; flagship runs on all threads, ensembles one thread per run; resolution and clock convergence studies to run ensembles at the cheapest setting that passes; short real-time runs only for founding and early digging |

---

## 15. Decisions taken

| Question | Decision |
|---|---|
| Voxel scale and default world | Resolution a parameter on the ladder 1 / 0.5 / 0.25 mm: 0.25 mm for watched and architecture runs, 0.5 mm for ensembles unless convergence shows a result moves (D57); 2.56 m arena over 1 m of soil, stored sparsely. Revised from 1 cm after the nest-architecture research, then from 0.2 mm after the voxel study |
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
- **D57** Resolution ladder 1 / 0.5 / 0.25 mm (was 1 / 0.5 / 0.2); `GEOM_RES`
  0.25 mm for watched and architecture runs; ensembles at 0.5 mm unless the
  convergence study shows a result moves (sections 3.1, 8).

### Revised from the voxel study (2026-12-13)

`docs/VOXEL-ENGINE-STUDY.md` (sections 1 to 14) was applied to this plan under
the decisions above; where they conflict, the decision wins.

**What changed.**

- Section 3.1: the 1 / 0.5 / 0.25 mm ladder (D57) and its arithmetic; a
  storage subsection: analytic background, 8^3 one-bit bricks with tiles and
  a material plane, a two-level directory with no hashing, a derived narrow-band
  distance field never saved, surface fields on a separate 1 mm grid, memory
  per run.
- Section 3.2: the per-ant query design: distance field, footprint normal,
  clearance, antennae marching along the surface, resting ants asleep (X34),
  and the decided queries the study did not benchmark (X27, X11/D53, X29).
- Section 3.3: one edit function, pellets executed voxel by voxel, the
  integer volume ledger (1/64,000 mm3 units), the simple-point test as an
  engine tool only, and the edit rate restated for real dig rates on the
  3,000 s clock.
- Section 3.4: use mark, occupancy history and dig age are surface fields,
  not per-voxel fields; integer field bricks (`u32` since 2026-12-22, X33).
- Section 3.7: determinism rules (no iterated hash map, no FMA or relaxed
  SIMD, integer world, pool order, two-phase ticks, native-against-wasm
  state-hash CI, model on the CPU).
- Section 3.8: the study's throughput restated for 180,000 ticks per
  sim-day; it reproduces D7's estimates.
- Section 3.9: keyframes (never the distance field), zstd, deltas, sizes,
  and the keyframe interval restated for the clock.
- Section 7, phase 1: the study's prototype order with numeric gates,
  restated for 0.25 mm and 3,000 s; what to do if a gate fails.
- Section 8: the convergence ladder, and what resolution each architecture
  measurement needs.
- Section 9: soil budget in the ledger; closure detection by flag, bounded
  search and flood fill.
- Section 10: the viewer ray-marches the bit bricks; cutaway, slice and cast
  are modes of one marcher; meshing for export only.
- Sections 11 to 13: stack additions; CI lints and the state-hash test; the
  browser is wasm32, single-threaded first, threads need cross-origin
  isolation.
- Section 14: the study's ranked risks, restated.

**Study recommendations not adopted, and why.**

- **Connectivity guaranteed by construction** (study 1, 5.5; section 14
  items 5 and 6): not adopted. Closures are allowed and dug through (X6 /
  D8), there is no reachability invariant, and fills, drops and settling are
  not tested. The simple-point test is kept only as an engine tool that flags
  a possible closure; the flood fill confirms and times closures instead of
  checking an invariant.
- **Every fill voxel passes the simple-point test; a voxel that fails is
  skipped** (study 5.3; section 14 item 5): not adopted, for the same reason
  (D8: no guard on fills). The study's loop-filling concern (loops
  unfillable forever) no longer arises.
- **Settling escalates to a search "and a recorded event" when it would
  break connectivity** (study 5.5): kept only as closure detection, not as
  enforcement.
- **0.2 mm as the finest level "if the owner keeps it"** (study 1, 6): the
  owner chose 0.25 mm (D57).
- **Throughput, lifetime and scrub figures at 14 s per sim-day** (study 1,
  4.6, 8, 9, 12; "3.5 to 7.5 hours per run"): superseded by `DAY_SECONDS`
  3,000 (D7) and restated in sections 3.8, 3.9 and 13 as estimates.
- **Edit-rate risk of tens of pellets per tick and a declared larger
  `PELLET_VOL` as the remedy** (study 5.2, 12 item 3; section 14 item 8):
  superseded by D7 and the load-drop decision: single real 0.25 mm3
  pellets, and on the 3,000 s clock the average is about 0.0035 digs per
  tick (section 3.3).
- **Rock cap and rock sides in the background function** (study 1, 2.1):
  removed by X28; the background is air, soil and slab glass.
- **The study's `CONTACT_R` 4 mm centre-radius contact grid** (study 2.3):
  replaced by the gap between body outlines (X27); the grid's cell is set by
  the largest outline.
- **Phase-1 gates at 0.2 mm** (study 13): restated for 0.25 mm (section 7);
  the coarse-walking-field experiment becomes 0.5 mm samples from 0.25 mm
  bits.
