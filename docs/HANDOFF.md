# Handoff — Formica 2

One page on where the work stands. Update it at the end of every session.

**Last updated:** 2026-12-22.

## Where things are

- **Phase 0 is closed** (2026-12-13): 19 subsystem specs, 16 research notes, the
  parameter registry, the targets, the open-decision list, the voxel study and
  the reference ensemble on v1.9.2.
- **A full review** (2026-12-22) found 83 faults in that material, three of which
  block phase 1. Findings, plan and evidence: `docs/review-2026-12-22/`.
- **The owner accepted all eleven recommendations** in section 2 of the review's
  plan on 2026-12-22. That plan is being worked through; its section 13 records
  what is done.
- **Stages 0 to 4 of that plan are done.** The specs are repaired and checked by
  `spec/checks/` on every push, and `spec/targets.md` is frozen: a target changes only
  with an entry in its section 18.
- **Phase 1 has begun.** Step 5.0 is done on a cloud machine: `crates/formica-bench`, with
  its results in `experiments/bench-5.0/`. The ant that spec 16 describes costs more than
  the one the budget was first made for.
- **Step 5.1 is done:** `crates/formica-core` has the world, digging, dropping, filling, the
  soil ledger and the closure flag, and passes its gates (`experiments/gates/5.1-store.txt`).
  The v1.x builds are now in `controls/`, their harness and probes in `tools/`.
- **Step 5.2 is done, with one gate missed:** ants walk on every surface and pass T-1-01 to
  T-1-06. Gate 2.1 (accuracy of the distance field) is missed by a little; the plan's section 7
  says why no smoother surface was built. Results: `experiments/gates/5.2-walk.txt`.
- **Step 5.3 is done:** a world of ants runs, the same natively, in WebAssembly and at any
  number of threads (`experiments/gates/5.3-replay.txt`); CI checks it on every push.
- **Step 5.4 is done:** marks on surfaces, their decay, the use mark and dig age, gate 4.1
  (`experiments/gates/5.4-marks.txt`). Spec 04 step 15 is changed: a fast mark decays in shorter
  passes.
- **Step 5.5 is done, with its gate missed:** a program is handed `Senses` and nothing else
  (`senses.rs`). Gate 2.4 (cost) is missed, by a little for what the benchmark also has and by 57 to
  90% with marks and open sky (`experiments/gates/5.5-senses.txt`). Speed is now the main
  worry: gate 3.1 will not be reached as things stand (plan section 7, *If a gate fails*).
- **Step 5.6 is done:** loose spoil settles, is touched and is picked up; gate 1.5b passes
  (`experiments/gates/5.6-spoil.txt`). A pellet moved costs more than the plan's estimate, so gate 3.4
  is one to watch.
- **Step 5.7 is done, with its speed gates missed** by a third to a half (`experiments/gates/5.7-world.txt`): 0.5
  million worker-ticks a second on one thread of the workstation, by estimate, where 1.0 was asked. All targets together
  now stand at 109 to 130 days (accepted: 54 to 88), or 57 to 68 with half the ants asleep.
- **Next is step 5.8** (`docs/FORMICA2-PLAN.md` section 7): snapshots and replay, gate 4. Not in `World` yet: the queen (she needs a field of her own, worked out where she
  is, a longer body and so a farther reach in `Near`), and brood and food items, whose outlines
  contact has to know as well.

## Read in this order

1. This page.
2. `docs/FORMICA2-PLAN.md` section 7: phase 1, step by step, with its gates.
3. `docs/review-2026-12-22/PLAN.md`: sections 9 and 13, for the repairs that come before
   each step of phases 2 and 3.
4. `spec/README.md`, then the spec you are working on.

`CLAUDE.md` has the working rules; `controls/README.md` has how v1.9.2 works and what it
measured.

## Needs the owner

- **The budget, before phase 2:** 109 to 130 days for all targets, where 54 to 88 were accepted. The ways out are in
  the plan, section 7, *If a gate fails*: a tick of 1/30 s, which halves it if step 5.10 finds that it changes nothing;
  counting the ants that rest; antennae read once for every mm of path; a smaller colony. Recommended: decide after step 5.10.
- **Gate 2.1:** accept the narrow miss, or have the smoother surface built (constrained
  surface nets) that the plan names for it. Nothing waits on the answer.
- **Two rules that step 5.5 had to add** and that can be reversed: an ant looks about her every 2 mm of
  path (OPEN-DECISIONS X40), and those who dig in the same tick take turns in a drawn order, not by
  age (X41).
- **Resting ants are no longer woken by who passes** (OPEN-DECISIONS X34, step 5.7). No chance changes; it can be reversed.
- **Three details that step 5.6 added** to how spoil behaves (OPEN-DECISIONS X32, the last entry): a lone
  pellet counts once, the lowest piece slides first, and nothing slides between two solids that meet at an edge.
- **Move the Field Manual's public link forward.** It is pinned to a version older
  than both rounds of corrections, so visitors still read the uncorrected text. On
  the manual's page on claude.ai: Share, then update the shared version.
- **Two merged branches can be deleted** if wanted: `claude/project-work-r8w9gi`
  and `claude/zealous-mayer-mv0n6b`.

## Needs the owner's workstation

- **The voxel study's benchmark code** is only in a temporary folder there:
  `C:\Users\Admin\AppData\Local\Temp\claude\s\904027463879\scratchpad\voxel-bench\`.
  Copy it to `experiments/voxel-bench/`. The study's memory and edit figures rest on
  it.
- **Run the benchmark there**, about three minutes, with nothing else running. It needs
  the Rust toolchain (rustup.rs) and Node:
  `cargo run --release -p formica-bench --bin bench -- --out experiments/bench-5.0/workstation.txt`,
  then, for gates 3.1 to 3.4 (about five minutes; the budget rests on it):
  `cargo run --release -p formica-core --example gates_world`.
  Every speed gate has to be measured on that machine too.

## History

- `docs/handoff/2026-12-13.md`: the handoff that started phase 0, as written.
  "HANDOFF section 6" and the like in the specs mean that file.
- `CHANGELOG.md`: every change, with what went wrong on the way.
