# A. World, terrain, excavation, fill, movement, spoil

Scope: specs 01, 02, 07, 08, 16, 17 with the plan, engine study, research notes, targets and registry behind them.
Paths are relative to the repo root; `NN:line` means spec/subsystems/NN-*.md; `plan` = docs/FORMICA2-PLAN.md.
Arithmetic was rerun in scripts/A-voxel-clearance.py and scripts/A-rigid-body-and-spoil.py. No simulation was run: outcomes that depend on emergent behaviour are marked PLAUSIBLE.

**Short answer to "could an engineer start tomorrow?"**
Step 1: yes for storage, directory, dig and the topology test; no for drop, partial voxels, settling and the material set (A3, A5, A6).
Step 2: no, until the body pose (A1) and the field's band (A2) are defined.

---

## A1 | blocker | phase 1 (step 2) | CONFIRMED (consequences computed; the trapping outcome PLAUSIBLE)
**The body's pose is undefined, and the literal reading does not work.**
Where: 16:47-53, 16:61-62, 16:82-86; plan:191-193; targets.md:278 (T-INV-06), :222 (T-1-03).
- 16:50 puts the segment's midpoint "on the surface", which places half the capsule inside solid. 16:83 says she stays "at standing height above the surface". No standing height has a value in any spec or in parameters.toml.
- 16:47 is one straight capsule. plan:191 samples clearance "at head and gaster after projection to standing height", which is an articulated body. These are different walkers.
- A rigid capsule contradicts 16:82-85 ("walks up a wall ... without a special case"): her head meets the wall 2 mm before her midpoint does, and 16:86 then turns her away.
- Rigid-body arithmetic (radius 0.47, segment 3.06 mm):
  - 90 degree bend, both arms width W: longest segment that passes is 2.54 mm at W = 1.7 and 3.05 mm at 1.88. So she cannot take a right-angle bend in a tunnel narrower than about 1.9 mm; the target range starts at 1.7.
  - She cannot reverse in a dead end narrower than her 4 mm length.
  - On the founding chamber's wall (semi-axes 8, 8, 3 mm) the smallest gap error at the equator is 1.53^2/(2*8) = 0.146 mm, and 1.04 mm when heading up the wall. The field's p95 error is 0.09 mm, so strict clearance blocks her from climbing from floor to shaft.
- T-INV-06 ("no ant ever inside solid, every tick", zero allowed) has no tolerance, although clearance itself carries that p95 error.
Consequence: two engineers would build two different walkers; the literal one can trap the first workers in the founding chamber.
Fix: in spec 16 step 3 define the pose as three beads (head, middle, gaster), each projected along the surface to `STAND_H` = `BODY_R` (0.47 mm). She fits where each bead's clearance is at least `BODY_R - CLEAR_TOL` (proposed 0.10 mm at 0.25, 0.15 mm at 0.5). Use the straight capsule only for contact and outline. Allow turning on the spot. State T-INV-06 with the same tolerance. Apply it to the queen. Register both parameters.
Effort: M

## A2 | high | phase 1 (step 2) | CONFIRMED (cost scaling PLAUSIBLE)
**The 1.2 mm distance band is narrower than the distances the rules ask for.**
Where: plan:147-152; 01:160-169; 16:54; 07:112-119; gate 1.3 (plan:656).
- Queen clearance needs 1.0 to 1.5 mm. A substrate-contact query needs `BODY_R + CONTACT_GAP` = 1.47 mm (2.47 at a gap of 2). Both exceed 1.2.
- The i8 format is not the limit: 127/8 voxels = 3.97 mm at 0.25 mm. The recompute box is. With a box of about 6+4R voxels a side, R = 5 to R = 10 costs (46/26)^3 = 5.5 times more. The plan's 0.05-0.15 ms per edit becomes about 0.3-0.8 ms, against gate 1.3's 0.2 ms.
Consequence: the queen's fit and substrate contact saturate and cannot be answered, or gate 1.3 fails after the band is widened.
Fix: either state band = 2.5 mm and restate gate 1.3, or keep 1.2 mm and specify that queen clearance and substrate contact scan the bits on demand. I recommend the second: one queen, and contact is asked rarely.
Effort: S

## A3 | blocker for the drop part | phase 1 (step 1) | CONFIRMED
**The edit function lacks a drop operation, a refused-drop rule, a home for partial voxels and one voxel order.**
Where: 01:223-228; 17:37-39, 17:53-62, 17:195; plan:137, 254-265, 658; 07:139-145.
- (a) 01:223 lists three operations: dig, fill, settle. A drop (load to loose spoil) is none of them, but 17:37 needs it and gate 1.5 tests "digs, fills, drops and settles".
- (b) 17:37 rests the pellet "on the surface where she stood", which is under her own body. 01:229 refuses solid where any ant body is. 17:195 claims enclosure for steps 9-11 only, not for the drop in step 2. No shape, search order or fallback is given, yet 17:58-61 says the hazard frees her everywhere.
- (c) plan:137 says "Occupancy is the only geometric state"; plan:262 says "a fill site accumulates units and flips a voxel". The remainder has no store, no place in the hash or keyframe, and no rule for a dig at 1 mm, where a pellet is a quarter voxel. It is also needed at finer levels as soon as `PELLET_VOL` is swept (0.2 mm3 = 12.8 voxels at 0.25 mm).
- (d) 07:144 removes "the solid nearest the chosen point first". plan:255 removes "the face voxel with most air in its 26-neighbourhood" and cites spec 07 step 8, which is another rule. Most air favours projections; 07 step 9 asks for the most recessed point.
Consequence: gate 1.5 cannot be written, and (d) changes tunnel shape.
Fix: add `drop` to 01 step 13: fill the free voxels nearest a point at her head, on supported surface, outside every body, within `CONTACT_GAP`; if there is no room she keeps the load, rolls again next tick, and the refusal is logged. Add a sparse integer remainder per site, included in ledger, hash and keyframe. Use one voxel order (distance to the chosen point, ties by counter-based draw) and correct plan:255-257.
Effort: M

## A4 | high | phase 1 (steps 1 and 11), only when bulking is not 1 | CONFIRMED
**Bulking creates soil.**
Where: 17:38-39, 17:104, 07:144.
- A dropped pellet occupies `PELLET_VOL * SPOIL_BULK`, but digging spoil removes `PELLET_VOL` of solid and yields a full pellet. At bulk 1.3, 0.25 mm3 of spoil holds 0.192 mm3 of soil and yields 0.25: 30% more soil per drop-and-dig cycle.
- A 0.25 mm spoil voxel would hold 1000/1.3 = 769.23 units, so the integer ledger is not exact.
Consequence: hidden at the default of 1.0; the first bulking sweep breaks mass balance.
Fix: picking up or digging spoil removes `PELLET_VOL * SPOIL_BULK` of spoil. Count spoil in pellet units, and allow only bulk values that give an integer number of ledger units, or carry the remainder of A3(c).
Effort: S

## A5 | high | phase 1 (gate 1.5, step 11) | CONFIRMED that it is undefined and that spoil can hang; endless creep PLAUSIBLE
**Settling is a wish, not an algorithm, and nothing guarantees that it stops.**
Where: 17:88-92, 17:237-238; plan:188-190.
- Local slope, neighbourhood, destination, order and tie-break are not defined.
- If slope is read from the engine's normal, the error is 8-15 degrees p95 at 0.2 mm (and larger at 0.5 mm in the study's table) against a repose of 40 degrees, swept 34-45. Slopes near 30 will sometimes read above 40, so a pile can creep forever and the sweep cannot be resolved.
- 17:91 blocks a slide into an ant "on that tick". 17:237 confines the work to spoil "disturbed that tick". Spoil held up by an ant is therefore never looked at again after she leaves, and hangs in the air.
Consequence: loss of determinism between implementations, possible non-termination, floating spoil.
Fix: a voxel rule with integer height steps. A spoil voxel moves only to a strictly lower free supported position, chosen by lowest height then a counter-based draw. Total height then falls with every move, so it must stop. Keep a persistent active list in state and hash; blocked voxels stay on it. Cap moves per tick and carry the rest over. Say there whether an unsupported lump of *soil* falls (plan:275 leaves it "before phase 3", but step 11 is phase 1).
Effort: M

## A6 | high | phase 1 (step 1 storage) | CONFIRMED
**Fill cannot be told from soil, and the decision's deadline is too late.**
Where: 01:200, 01:226; 07:165-169; plan:133-137; OPEN-DECISIONS.md:30 (D35 "can wait"), :33 and :1127-1135 (D51 "before phase 3 ... decide with D35"); targets.md:916-930.
- A fill makes "soil". Obstruction digging needs fill told apart from "undisturbed soil". Storage keeps a material only where a solid differs from the background, so refilled soil is identical to undisturbed soil by construction.
- 07 and 08 also name "collapsed material". No rule produces collapse.
- The two records disagree on when to decide, and both miss that the answer fixes the material plane, keyframe format and state hash in phase 1 step 1.
Consequence: as the target itself says, T-3e-08 is expected to fail; changing it later breaks saved runs.
Fix: add a fourth solid, `fill`. Two bits already hold soil, spoil, fill and glass. Whether ants react to it can remain a phase-3 choice. Move D35's storage half and D51 to "before phase 1". Delete "collapse" until a rule makes it.
Effort: S

## A7 | high | phase 3 | CONFIRMED
**As written, no fill can ever happen.**
Where: 08:109-119.
- The point must be within `CONTACT_GAP` of her own head (08:109-110). Condition c rejects the site if any ant "is in contact with it (gap ... at most `CONTACT_GAP`), tested by id with no self-subtraction". She always is. 07:117 has the correct wording: "no other ant".
Consequence: a mechanism that never fires (non-negotiable 4).
Fix: "no *other* ant, brood item, food item or the queen intersects or is in contact with the deposit, and the deposit does not intersect her own body."
Effort: S

## A8 | high | phase 3 | CONFIRMED
**`CELL_COMMIT`, undefined dig age, and no `inside` condition break the fill rule in other ways.**
Where: 08:109, 08:114-115, 08:130-133, 08:266; 01:207; targets.md T-3f-02, T-3f-07.
- `CELL_COMMIT` is 240 sim-days. T-3f-02 is measured at day 88 and wants 0.67-6% filled: nothing dug in the fixture can be filled by then, so it must read about 0. T-3f-07's "share of dug volume refilled within `CELL_COMMIT`" is 0 by construction, so that half tests nothing.
- Dig age is stamped only by a dig. It is undefined on the founding cavity, the arena, spoil and fill surfaces.
- "Nest surface" (08:109) has no meaning, since 01:207 removes the nest tag. Step 6 lets a state-6 hauler fill with no `inside` test. On unmarked outside ground `u` is about 0, so the drive is 1. If undug surface counts as old, she cements her load a few body lengths outside (1.2 tests/s at 22 mm/s is 18 mm) and the crest rule is pre-empted.
Fix: require `inside` (spec 18's sense) in steps 4 and 6. Define the age of never-dug surface as the age since world build. Default `CELL_COMMIT` to at most 28 days, or evaluate T-3f-02 only at sweep values below 88. Replace T-3f-07's second half with a fixed window such as 30 days.
Effort: S

## A9 | high | phase 3 | CONFIRMED (arithmetic)
**A 15-day use mark cannot drive digging on the time scale of its own targets.**
Where: 07:103-126, 07:331-338; targets.md:851-871; D34.
- u(t) = density * (1 - exp(-t/15 d)), from 0. At the densest possible monolayer (1 ant per 3.76 mm2 = 0.266/mm2), u reaches `DIG_USE` = 0.068 after **4.4 days**. No digging starts before that.
- T-3e-03 wants half the final area within 5-17.6 hours. Reaching 0.068 in 12 hours needs 2.07 ants/mm2, about 8 layers.
- T-3e-04 wants a threefold rate within 0.25 sim-day of adding workers. In that time u can move by 1.7% of the density change.
- D34's recommended option (the slow mark) therefore fails the tests that D34 names as its judges.
- Related: at the measured surface to volume ratio (217,000 mm2 per 289 cm3), a density of 0.068 stops evenly spread ants near 20 mm3 per worker, half the 40-80 target. D33 is open; its sweep must include values near 0.02-0.03.
Fix: drive digging from a fast local crowding signal (contact rate averaged over tens of motion-minutes, held by the ant). Keep the 15-day mark for fill only. Record it in D34.
Effort: M

## A10 | high | phase 1 (step 7) | CONFIRMED (arithmetic)
**The use mark rounds to zero in the planned field format.**
Where: plan:301-307; 07:103-106.
- Deposit per tick is 1/3.76/(15 * 180,000) = 9.9e-8 ants/mm2. A u16 with full scale 1 has a step of 1.5e-5, about 155 times larger; at full scale 0.27 it is still about 40 times larger. Decay applied in small steps rounds away in the same manner.
- This is a consequence of the clock change: a sim-day is now 180,000 ticks, 214 times more than at 14 s.
Consequence: u stays 0 for ever, so digging never starts and fill drive is always at its maximum.
Fix: accumulate integer ant-ticks per field cell in a u32 and fold them into the mark in the scheduled daily pass. Check the trail and home-range deposits for the same fault.
Effort: S

## A11 | high | phase 3 | text CONFIRMED, outcome PLAUSIBLE
**Obstruction digging excludes the ants that are most likely to be sealed in.**
Where: 07:165-178; 03:306; 04:179; targets.md:916.
- It needs a state with a direction cue (2, 3, 4, 5, 8). Idle (0) and laden (6, 9, 1) ants never qualify, although a sealed pocket will mostly hold idle ants.
- "The way her cue gives her" is often undefined at a plug: "New surface starts at zero" (04:179), so marks on the plug are zero and an antennal gradient points away from it.
Consequence: T-3e-08 (no closure that cuts off a live ant lasting over 1 sim-day, all runs) is at risk, and X6/D8 rests on this rule.
Fix: trigger on contact alone. Any worker with empty mandibles, in any state, whose forward clearance is blocked by loose spoil or fill in contact, digs at the rate of step 14. A laden one is covered by the drop hazard and then qualifies.
Effort: S

## A12 | medium | phase 3 | text CONFIRMED, outcome PLAUSIBLE
**The crest rule fires at the lip of the hole.**
Where: 17:64-72, 17:93-97, 17:112; 18:92, 18:391.
- She drops "where the surface under her turns from rising to level", read on "the rim of any entrance". Leaving a vertical shaft for flat ground is exactly that, and the lip sees about half the sky, equal to `SKY_OPEN_FRAC` 0.5.
Consequence: pellets land on the rim and fall back in. CLAUDE.md records spoil heaped in the hole as a past bug, and 17:112 and T-3e-12 want a ring set back from it. No length or angle defines "rising" or "level" either.
Fix: compare slope over the last `CREST_L` of path (proposed 4 mm, FREE) walked wholly outside, with a minimum rise before the crest. A lip then never qualifies. Register both parameters.
Effort: S

## A13 | medium | phase 1 (gate 3.4), phase 3 | n CONFIRMED (arithmetic), load PLAUSIBLE
**"Pellets she touches" counts buried volume, so spoil churn may dominate the edits.**
Where: 17:42-44, 17:55; plan:277-291.
- `n` is spoil *volume* within `CONTACT_GAP` over pellet volume. A worker lying on a spoil bed has 9.8 mm3 within 1 mm: n = 39, most of it buried. The source's count is over a voxel's neighbours, at most 26.
- At n = 39 she drops at 4.3/s and picks up at 1.1/s, one cycle about every 1.1 s. 500 idle ants on spoil make about 15 edits per tick; the plan budgets 0.0035 digs times 2 to 4.
- At 0.05-0.15 ms per edit that is 0.75-2.25 ms per tick, all in the serial phase.
Fix: count only exposed pellets touching her (surface voxels, divided by voxels per pellet face), capped at the source's range. Log pickups and drops, and run gate 3.4 also with a spoil-churn load.
Effort: S

## A14 | medium | phase 1 | CONFIRMED
**Phase-1 gates test things that are built later, and some cannot pass.**
Where: plan:631-672; targets.md:205-243.
- Gate 1.5 needs drops and settling (step 11). Gate 1.3 needs the distance field (step 2). Step 3's 5,000-ant world needs stable ids (8) and conflict resolution (9). Gate 1.1 already contains step 12's slab cases.
- Occupancy: gate 2.2 allows 10%, T-1-01 allows 5%.
- T-1-03 runs at 0.5 mm with rule ALL. Voxelising tunnels at random offsets (120 each, clearance = distance to nearest solid voxel centre minus half a voxel): at 0.5 mm a 0.8 mm tunnel admits a worker in 5% of placements, and a 1.2 mm tunnel admits her in only 78%. At 0.25 mm both are right in all placements.
- T-1-04 and T-1-05 are gate-1 targets needing slope slowing, which no phase-1 step builds and whose parameters are unset (A15).
Fix: split gate 1.5 (digs and fills at step 1; drops and settles at step 11). Move 1.3's field half to step 2. Put steps 8 and 9 before 3. Use 5% in both places. Run 0.8 and 1.2 mm only at 0.25 mm. Add slope slowing to step 2.
Effort: S

## A15 | medium | phase 1 (step 2, step 9) | CONFIRMED
**The walker has rules without values.**
Where: 16:86, 16:145-147, 16:215; 07:132; parameters.toml:438; OPEN-DECISIONS.md:488-496.
- `WANDER` is given only as "tick-independent form". The deflection angle ("a random angle"), the motion tick, and the region and threshold for "the way ahead is full" have no values, and the last two have no names.
- D6 (substrate reach) says spec 16 must name it "before phase 1 code reads it", but is indexed "before phase 3". Phase-1 step 9 reads it.
Fix: v1.x adds (rnd-0.5)*2.3*4*dt per tick at dt = 1/60. The equivalent heading diffusion is 0.1176 rad2 per motion-second: use a Gaussian step of 0.343*sqrt(dt) rad as the default. Declare deflection as uniform on 90-270 degrees (v1.x form), tick = 1/60 s, `AHEAD_R` and `AHEAD_FULL` as FREE. Move D6 to before phase 1; `CONTACT_GAP` at the head already answers it (07:112-115), so it may simply be closed.
Effort: S

## A16 | medium | phase 1 (gate 2.3) | PLAUSIBLE
**Three marching steps are too coarse for a thin wall.**
Where: plan:195-200, 661.
- 4.5 mm in three steps is 1.5 mm each. In a 1.7 mm tunnel (radius 0.85) a sideways tangent step of 1.5 mm ends about 0.87 mm outside the tunnel, past the middle of a 1 mm wall, so it projects to the neighbouring gallery. That is the error marching was meant to prevent.
Fix: step at most 0.5 mm: 9 steps for each of 3 antennae = 27 samples, against 13 in the costed kit. Restate gate 2.4, or skip the march when clearance is large.
Effort: S

## A17 | medium | phase 1 (step 2) | CONFIRMED (arithmetic; built radii depend on the clearance measure used in A14)
**The queen's shaft check has no margin and checks the declared size, not the built one.**
Where: 01:128-139, 01:160-169; targets.md T-1-06; parameters.toml:3749-3757.
- 2 * (1.0 + 0.5) = 3.0 mm equals the shaft exactly. The built hole may be off by one `GEOM_RES`. In voxelised 3 mm shafts the largest sphere that fits has radius 1.38-1.41 mm at 0.25, 1.25-1.50 at 0.5 and 1.01-1.46 at 1 mm. A queen of radius 1.5 passes the check and then does not fit (0 of 120 placements at 0.25 mm, about 1% at 0.5).
- An allowance of 0.25 mm fits in every placement at 0.25 and 0.5 mm.
- `QUEEN_GASTER_ALLOW` has no default, although her capsule needs one.
- 01:129-130 still says "swept 2 to 5 mm"; D55 and 01:158 say 2.5 to 5. A 2.0 mm shaft passes no queen with any allowance.
- The rest is consistent. Two workers need 1.88 mm side by side, so below that they pass only by overlapping, which 16:77 declares. A 9 mm queen fits the 16 x 6 mm chamber. If she is rigid she cannot turn from shaft to chamber at radius 1.5 (4.4 mm available, 6 needed); A1's beads remove this.
Fix: default allowance 0.25. Test the *built* field along the shaft for her clearance minus `CLEAR_TOL`. Round built holes up, never down. Correct the sweep text.
Effort: S

## A18 | medium | phase 3 | cone heights CONFIRMED (arithmetic), frequency PLAUSIBLE
**Closing a tunnel to a body takes about three pellets, not ten.**
Where: 07:459-462.
- Ten pellets fill 1 mm of a 1.7 mm tunnel. A body is stopped once the gap is under 0.94 mm. As a 40 degree cone, 1, 2, 3 pellets stand 0.55, 0.70, 0.80 mm high, leaving 1.15, 1.00, 0.90 mm.
- Separately, digging the most recessed point first with a pit about 1 mm wide has no widening rule, so tunnels may come out near 1-1.5 mm, below the 1.7-3.7 aim (X7 is open).
Consequence: closures will be several times more frequent than the spec expects, which makes A11 matter more.
Fix: correct the figure; report tunnel width as soon as digging runs.
Effort: S

## A19 | low | phase 1 (text) | CONFIRMED
**Stale text that would mislead an implementer.**
- 17:135 "Step 5 is this rule": it is step 6.
- plan:257 "spec 07 step 8": it is steps 9 and 10.
- Spec 01 gives the founding volume as 955 mm3 (01:170) and about 1.1 cm3 (01:262, 01:447), and a 4 mm shaft at 01:305.
- parameters.toml's `GEOM_RES` note says specs still use 0.2 mm, and its `BODY_R` note says spec 08 has it "FREE until sourced"; neither is true now.
- Spec 03's transition table for state 7 omits 07 step 8's condition (`u < DIG_USE` or `DIG_SEEK_MIN` walked). `DIG_SEEK_MIN` is unset and must be below the distance walked in `DIG_PATIENCE` (44 mm), or that exit never fires.
Effort: S

---

## Checked and found sound
- Spec 02: damping depth 2.24 m, amplitude 0.58-0.64 and lag 26-31 days at 1 m, matching note 15.
- Founding volumes (about 804 + 155 mm3). Pellet = 16, 2, 1/4 voxels at 0.25, 0.5, 1 mm. Ledger units.
- Dig rates at 3,000 s: 96-288 pellets per ant-day is one per 625-1,875 ticks; 630 per day is 0.0035 per tick; 5,000 diggers make 2.7-8 per tick. At 9-10 s per 10 cm haul, 288 hauls take about 2,900 s: the top rate just fits a sim-day and would not for deeper hauls. The 86,400 s convergence runs cover this.
- Mean carry before a spontaneous drop: 880 mm.
- Apart from A4, conservation holds. No rule in these six specs has an ant read a colony total.

## Reading record
- Read in full: BRIEF.md; specs 01, 02, 07, 08, 16, 17; plan; VOXEL-ENGINE-STUDY.md; HANDOFF.md; spec/README.md; research 12, 13, 15, 16, 17, 18, 19 (15 without its first lines).
- Read in part: OPEN-DECISIONS.md, targets.md, specs 03, 04, 18, research 11, parameters.toml (all entries owned by the six specs), formica.html (about 40 lines).
- Not read: specs 05, 06, 09-15, 19; research 01-07 and 14; lessons.md.
