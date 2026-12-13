# Brief: voxel-engine optimisation study

Launch as a subagent on Opus 5.5 at high effort, with web access. Paths are
relative to the repo root. The text below is the brief as given in the cloud
session, with the note about a loaded container removed.

---

You are the voxel-engine expert for "Formica 2", a planned ground-up rebuild of
an ant-colony simulator. Nothing is implemented yet. The owner wants the world's
voxels to use as few resources (memory, CPU, storage, bandwidth) as possible,
and wants your study before any engine code is written. Your output decides the
phase-1 engine design.

## Read first
- `docs/FORMICA2-PLAN.md` — sections 2, 3 (especially 3.1 to 3.4, 3.7, 3.9),
  7 (phases 1, 2, 4, 8), 8 (resolution convergence), 11, 13, 14.
- `spec/subsystems/16-movement-on-surfaces.md`, `17-granular-spoil.md`,
  `07-excavation.md`, `08-backfilling.md`, `01-world-and-terrain.md`.
- `spec/research/11-nest-architecture.md`, `12-digging-rules-3d.md`,
  `15-soil-temperature-and-spoil.md`.

## The workload, as currently specified
- Geometry resolution is a parameter, default 0.2 mm, also run at 0.5 and 1 mm
  for a convergence study. No rule may mention a voxel; rules use millimetres.
- World: 2.56 m square arena, a rock cap, 1 m of soil. At 0.2 mm that is
  12,800 x 12,800 x 5,000, about 8 x 10^11 voxels. Undisturbed soil and open air
  must be implicit.
- Materials: air, soil, rock, loose spoil, glass. Possibly later per-voxel
  attributes (dig age, occupancy history at coarser resolution).
- Real nests: about 0.04 to 0.08 cm3 of void per worker; tunnels 1.7 to 3.7 mm
  wide; chambers 4.4 to 7.6 mm thick; nest bulk in the top 0.3 m, shafts to
  0.7 m. A mature colony is about 5,000 workers (phase 8 wants field scale
  later), so a mature nest is roughly 30 million void voxels at 0.2 mm plus
  their walls.
- Ants: bodies about 4 mm long. Every ant, every tick, needs: distance to and
  direction of the nearest solid (surface normal), clearance for her body,
  walking along the surface in any orientation, contact sensing of nearby ants
  and items, and field samples at about 1 mm resolution at three antennal
  points. Tick is 1/60 motion-second; one sim-day is 840 ticks; a 15-year
  lifetime run is about 4.6 million ticks. Up to several thousand ants.
- Edits: a dig removes a pellet of about 0.25 mm3 (about 31 voxels at 0.2 mm)
  from a face; a fill places one; loose spoil settles to an angle of repose by a
  local rule. Every dig and fill must pass a topological safety test (3D
  simple-point, (6,26) connectivity, currently specified per voxel; for a
  pellet-sized blob it is unresolved). A connectivity invariant (all open space
  reachable from the entrance) is checked on samples.
- Fields: trail pheromone and home marking on surfaces at about 1 mm, sparse,
  decaying.
- Determinism: runs must replay bit-for-bit, natively and in the browser (Rust
  core compiled native and to WebAssembly). Counter-based RNG. Snapshots at
  intervals plus deterministic replay for scrubbing.
- Targets: the owner's workstation (AMD Ryzen 7 9800X3D, 8 cores / 16 threads,
  96 MB L3 with 3D V-Cache, 64 GB DDR5, RTX 5090 with 32 GB) and a browser build
  (WebAssembly in a Web Worker, WebGPU renderer). Ensembles of many runs in
  parallel on the workstation (parallelism across runs).
- Rendering: WebGPU; views include a cutaway, a slice plane, free orbit and a
  "cast" view of the excavated space.

## What to answer
1. **Representation.** Compare seriously, with numbers for this workload:
   hashed sparse bricks (e.g. 8^3 or 16^3 bricks in a hash map), VDB-style
   hierarchies (OpenVDB/NanoVDB), sparse voxel octrees and DAGs, run-length or
   interval columns, narrow-band signed distance fields, and hybrids (for
   example occupancy bits for topology plus a coarse SDF for walking). Which
   one, at what brick size, storing what per voxel. Estimate bytes per mature
   nest at 0.2, 0.5 and 1 mm.
2. **The per-ant queries are the hot loop.** How to make nearest-surface
   distance, normal, clearance and walking cheap: precomputed narrow-band SDF
   updated locally after edits vs on-demand queries; per-ant caches; layout
   given the 96 MB L3; expected cost per ant per tick and ticks per second for
   5,000 ants at each resolution. Is real-time viewing possible, and how many
   sim-days per second in a headless ensemble?
3. **Edits.** Cost of a dig or fill including the topological test and any SDF
   update; how to do the simple-point test for a blob efficiently (or whether to
   dig per voxel internally while the rule speaks in pellets); spoil settling
   cost; the connectivity invariant (incremental vs periodic flood fill).
4. **Can the cost be cut without losing the science?** Adaptive resolution
   (fine only near ants or near the surface), idle regions, coarse geometry for
   movement with fine geometry only for measurement, or 0.2 mm for viewing and
   measuring while ensembles run coarser. Say plainly where 0.2 mm is wasteful
   and what the cheapest design is that still lets tunnel width, chamber
   thickness, void per worker and depth distribution be measured.
5. **Determinism.** Integer or fixed-point geometry vs floats; anything in the
   chosen structures (hash iteration order, parallel updates) that would break
   bit-identical replay across native and WebAssembly.
6. **Browser constraints.** WebAssembly memory limits (32-bit 4 GB; current
   status of memory64), threads and SharedArrayBuffer requirements, and what
   nest size fits.
7. **Snapshots and storage.** Compression for snapshots and replay; size per
   snapshot for a mature nest; delta snapshots.
8. **GPU.** How the renderer should get the geometry (brick upload, meshing vs
   ray-marching the sparse structure), and whether the GPU should do anything
   for the simulation (the plan says no, for determinism; challenge that if
   warranted, but keep determinism).
9. **Existing work and libraries.** Papers, engines, Rust crates for sparse
   voxel storage, SDF maintenance under edits, and voxel walking agents; what
   to use and what to avoid, with licence (must be free and open source).

## How to work
- Use web research. Cite sources with URLs; cite nothing not found in the
  session.
- Show arithmetic; label estimates as estimates.
- Write benchmark programs (Rust, Node, Python) outside the repo, under a
  scratch directory. On the workstation, measured numbers are real: report CPU,
  thread count, and whether other work was running.
- Do not edit any repo file except the deliverable. Do not commit.

## Deliverable
`docs/VOXEL-ENGINE-STUDY.md`:
1. Recommendation in one page: representation, brick size, per-voxel data, how
   ants query it, how edits work, default resolution policy, and memory and
   throughput budgets on the workstation and in the browser.
2. Workload model with the arithmetic.
3. Alternatives considered, each with numbers and the reason for rejecting or
   keeping it.
4. Questions 2 to 9, each in its own section.
5. Risks and unknowns, ranked.
6. A phase-1 prototype plan: what to build first, measurements, and pass/fail
   gates with numbers.
7. Changes recommended to the plan or specs (listed, not made).
8. Sources.

Report back: the recommendation in a few lines, the memory and throughput
budget table, the top three risks, and the recommended plan or spec changes.
