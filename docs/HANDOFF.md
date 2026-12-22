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
- **No engine code exists yet. Next is step 5.0**, the benchmark workspace, then 5.1
  (`docs/FORMICA2-PLAN.md` section 7).

## Read in this order

1. This page.
2. `docs/FORMICA2-PLAN.md` section 7: phase 1, step by step, with its gates.
3. `docs/review-2026-12-22/PLAN.md`: sections 9 and 13, for the repairs that come before
   each step of phases 2 and 3.
4. `spec/README.md`, then the spec you are working on.

`CLAUDE.md` still describes the v1.x layout; its rules on evidence, controls and
method apply in full. It is rewritten in phase 1, step 5.1.

## Needs the owner

- **Move the Field Manual's public link forward.** It is pinned to a version older
  than both rounds of corrections, so visitors still read the uncorrected text. On
  the manual's page on claude.ai: Share, then update the shared version.
- **Two merged branches can be deleted** if wanted: `claude/project-work-r8w9gi`
  and `claude/zealous-mayer-mv0n6b`.

## Needs the owner's workstation

- **The voxel study's benchmark code** is only in a temporary folder there:
  `C:\Users\Admin\AppData\Local\Temp\claude\s\904027463879\scratchpad\voxel-bench\`.
  Copy it to `experiments/voxel-bench/`. Every engine figure in the plan rests on
  it.
- The Rust toolchain is not installed there yet. Step 5.0's timings and every
  speed gate have to be measured on that machine.

## History

- `docs/handoff/2026-12-13.md`: the handoff that started phase 0, as written.
  "HANDOFF section 6" and the like in the specs mean that file.
- `CHANGELOG.md`: every change, with what went wrong on the way.
