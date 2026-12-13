# Voxel-engine study for Formica 2

Written 2026-12-13 for the phase-1 engine design, before any engine code. It
answers the brief in `docs/handoff/brief-voxel-expert.md`.

How to read the numbers. **Measured** means a benchmark program run on the
owner's workstation in this session (section 2.4 gives the conditions).
**Estimate** means arithmetic from measured or cited figures, with the
arithmetic shown. There is no Rust toolchain on the workstation (`cargo` and
`rustc` are not installed), so every timing is a **Node.js number, not a Rust
number**; section 2.4 says how Rust is expected to differ, and the phase-1
gates in section 6 are written so that the Rust prototype either confirms or
overturns them.

---

## 1. Recommendation (one page)

**Representation.** A fixed-depth, VDB-like sparse grid with no hashing:

- **Background is a function, not data.** Air above the cap, the rock cap,
  soil below, the rock sides and floor and the glass of the slab are given by
  an analytic layer function of position (spec 01 steps 2 to 7). The arena
  floor, undisturbed soil and open air cost nothing, at any resolution.
- **Storage holds only what differs from the background**, in **8x8x8 bricks
  of 1 bit per voxel (air or solid): 64 bytes, exactly one cache line.** A
  2-bit material plane (soil, loose spoil, rock, glass) is attached only to
  bricks that contain a solid other than the background's. Bricks that are
  entirely air carry a tile flag and no payload.
- **Directory:** a dense top table over the whole world of 64x64x64-voxel
  nodes, each node a 512-entry table of brick indices into one brick pool.
  Two dependent loads per lookup, no hash, no iteration-order question
  (12.6 MB for the full 2.56 m x 2.56 m x 1 m world at 0.2 mm, plus 2 KB per
  touched node).
- **Derived and never saved: a narrow-band signed distance field**, one
  `i8` per voxel in 1/8-voxel units, band at least 1.2 mm, held for every brick
  with air in it plus a one-brick halo of solid. It is a pure function of the
  occupancy bits, computed lazily per brick and re-computed exactly in a small
  box after each edit (separable squared Euclidean distance transform on
  integers). Because it is a pure function of the bits, the cache can never
  change a result.
- **Surface fields** (trail, home marking, use mark, dig age) live in their own
  sparse grid at 1 mm, 4x4x4 bricks of `u16` fixed point. Not per voxel.

**How ants query it.** Distance and normal come from trilinear interpolation
of the stored field and its analytic gradient (8 bytes read, usually from one
brick). The ant's "up" is the gradient averaged over a +-0.3 mm footprint
(4 extra samples), which halves normal noise (measured at 0.2 mm: mean 4 to
7.5 degrees, 95th percentile 8 to 15, against 10 to 13 and 19 to 24 for a
single sample).
Clearance is the same field sampled at head and gaster after projection to
standing height. An ant that has not moved and whose bricks have not been
edited re-uses her cached pose: geometry costs nothing for a resting ant, and
the cache is exact.

**How edits work.** One edit function. A pellet is spoken of in mm3 but
executed voxel by voxel, in a deterministic order, each voxel a single
operation; every fill voxel passes the (6,26) simple-point test before it is
placed, so a pellet is a sequence of simple-point changes and preserves
topology by construction. Digs do not need the air-side test (adding air can
never disconnect air; the loops it makes are real anastomoses). Volume is kept
in an integer ledger of 0.001 mm3 units, so a pellet is exactly conserved at
every resolution (31 or 32 voxels at 0.2 mm, 2 at 0.5 mm, a quarter of a
voxel at 1 mm). The connectivity invariant holds by construction for digs and
fills; only spoil settling can break it, so settling runs the same local test
and escalates to a search only when it fails. A full flood fill is an observer
check at keyframes.

**Default resolution policy.** Keep resolution a parameter. Use a
factor-of-two ladder, **1, 0.5 and 0.25 mm**, instead of 1, 0.5 and 0.2 (a
pellet is then exactly 16 voxels and a 4 mm body 16 voxels, and the
convergence study can extrapolate). Run ensembles at **0.5 mm** unless the
convergence study shows a result moves between 0.5 and 0.25 mm; run viewing,
measurement and the convergence arm at 0.25 mm (or 0.2 mm if the owner keeps
it). The per-ant hot loop costs nearly the same at every resolution
(measured); what fine resolution costs is edits, flood fills, snapshots and
cache residency in ensembles.

**Budgets, mature nest (5,000 workers, 289 cm3 of void).**

| | 0.2 mm | 0.5 mm | 1 mm |
|---|---|---|---|
| Geometry and fields in memory, per run | ~130 MB | ~26 MB | ~14 MB |
| Geometry keyframe, compressed (zstd 3) | 2.0 MB | 0.33 MB | 0.09 MB |
| Per-ant tick, full query kit, **measured in Node** | 1.78 us | 1.59 us | 1.45 us |
| 5,000 ants, ticks/s, one thread, **measured in Node** | 112 | 126 | 138 |
| Same hot loop, native Rust, ticks/s, **estimate** (x2.5 to 4) | 280 to 450 | 310 to 500 | 340 to 550 |
| Sim-days/s, one run, Rust with behaviour and edits, **estimate** | 0.2 to 0.38 | 0.24 to 0.46 | 0.27 to 0.5 |
| 16-run ensemble, aggregate sim-days/s, **estimate** (Node measured: 1.46 at 0.5 mm with 16 runs, 0.78 at 0.2 mm with 8) | 1.5 to 3.5 | 2.3 to 4.5 | 2.6 to 4.9 |
| Browser (wasm32, one worker thread), ticks/s with behaviour, **estimate** | 85 to 250 | 100 to 300 | 115 to 320 |

Real-time viewing (60 ticks/s) is comfortably possible at every resolution,
natively and in the browser, even single-threaded. A 15-year lifetime at full
5,000-worker population is 4.6 million ticks, which is **3.5 to 7.5 hours per
run natively at 0.2 to 0.5 mm** (estimate), not the minutes v1.x took; a
population-weighted lifetime is roughly half that. wasm32's 4 GB is 30 times
what a mature nest needs at 0.2 mm; memory64 is not needed.

---

## 2. Workload model

### 2.1 The world

At 0.2 mm the default world is 12,800 x 12,800 x 5,000 = 8.2 x 10^11 voxels.
Dense, that is 102 GB at one bit per voxel and 819 GB at one byte. Even the
nest's own bounding box in the synthetic nest below (about 0.5 x 0.5 x 0.75 m)
is 2.3 x 10^10 voxels, 2.8 GB of bits. Dense storage is ruled out; the only
question is which sparse form.

Most of the world is never touched: the 6.6 m2 arena is a flat plane of rock
cap until spoil lands on it, and 1 m of soil is undisturbed except where the
nest is. A function of `z` (and of `x, y` for the rock sides and slab glass)
describes all of it, so storage scales with what ants have changed, which is
what spec 01 already demands ("memory in use scales with excavated volume").

### 2.2 A synthetic mature nest

Every memory and throughput number below comes from one synthetic nest built
to the targets in `spec/research/11` (program `nest.mjs`, section 2.4). It is
an estimate generator, not a claim about real nests.

- 5,000 workers x 0.06 cm3 per worker (inside the measured 0.04 to 0.08)
  = 300 cm3 target; the voxelised union came to **289 cm3**.
- 60% of the void in chambers, 40% in tunnels ("more of the excavated volume
  was chambers than tunnels", Tůma & Frouz via note 11). 99 chambers: flattened
  ellipsoids 4.4 to 7.6 mm thick, 10 to 20 mm wide, 30 to 50 mm long
  (*L. niger* CT thickness; *L. neoniger* casts for width and length), random
  yaw, depth exponential with a 90 mm mean truncated at 300 mm, within a
  120 mm radius of the entrance.
- 6,870 tunnel segments of about 3 mm, 1.7 to 3.7 mm across, joining each
  chamber to the nearest existing tunnel, plus three shafts to 0.55 to 0.7 m
  and dead-end exploratory tunnels until the volume target was met. About 20 m
  of tunnel in all (arithmetic: 0.4 x 289,000 mm3 / pi (1.35 mm)^2).

Measured on that nest:

| | 1 mm | 0.5 mm | 0.2 mm |
|---|---|---|---|
| Air voxels | 289,238 | 2,312,076 | 36,135,991 |
| Air voxels touching solid (6-neighbour) | 178,473 | 813,557 | 5,422,546 |
| Surface area, estimate from the line above | 0.178 m2 | 0.203 m2 | 0.217 m2 |
| 8^3 bricks containing air | 5,513 | 20,266 | 148,055 |
| ... of which entirely air | 0 | 279 | 24,914 |
| Solid halo bricks the SDF also needs | 2,239 | 6,114 | 27,329 |
| Air fraction of an air-holding 8^3 brick | 10% | 22% | 48% |
| z-runs (vertical intervals of air) | 85,524 | 347,155 | 2,180,759 |

The surface area converges (0.178, 0.203, 0.217 m2), so at 0.2 mm the nest is
about **0.22 m2 of wall around 0.29 litres of void**. The void is thin
everywhere: tunnels are 1.7 to 3.7 mm across, so almost every air voxel is
within a millimetre of a wall. This is why a narrow-band distance field
covers essentially the whole nest, and why bricks at 0.2 mm are half full.

### 2.3 What each ant needs each tick

From spec 16 and the brief: position on the surface, distance and direction
to the nearest solid, clearance for a capsule 4 mm long and about 0.4 mm in
radius (head widths 0.5 to 1.0 mm, note 16), a step of 22 mm/s x 1/60 s
= 0.37 mm, three antennal field samples 4.5 mm ahead, contact with ants within
`CONTACT_R`, and a deposit on the surface field. The benchmark's "full kit"
does all of these per ant per tick:

- 5 distance-and-gradient samples for position and the footprint normal,
- 1 for the step's re-projection to standing height,
- 4 for clearance (head and gaster, each projected then re-sampled),
- 3 for the antennal points, plus 3 reads of a 1 mm surface field,
- 1 contact query in a hashed uniform grid rebuilt every tick
  (`CONTACT_R` 4 mm; mean 7.8 to 8.4 neighbours found),
- 1 field deposit.

13 field samples per ant per tick, 5,000 ants: 65,000 samples per tick,
55 million per sim-day (840 ticks).

### 2.4 Benchmarks: what was run, and on what

All programs and outputs are in
`C:\Users\Admin\AppData\Local\Temp\claude\s\904027463879\scratchpad\voxel-bench\`:

| Program | What it measures | Output |
|---|---|---|
| `world.mjs`, `nest.mjs` | sparse store (two-level directory, 8^3 bricks); synthetic nest | |
| `stats.mjs` | counts, bytes per representation, snapshot compression | `stats-{1.0,0.5,0.2}.json` |
| `sdf.mjs`, `sdfq.mjs` | narrow-band SDF; distance and normal accuracy | `sdfq-cube.out`, `sdfq-centre.out`, `sdfq-foot.out` |
| `ants.mjs` | per-ant hot loop, 5,000 ants, 600 measured ticks after 300 warm-up | `ants-5000.out`, `ants-5000-pre.out`, `ensemble-0.5.out`, `ensemble-0.2.out` |
| `edits.mjs` | pellet dig and fill, simple-point test, local SDF update, full flood fill | `edits.out`, `edits-edt.out` |

Conditions: AMD Ryzen 7 9800X3D, 8 cores / 16 threads, 64 GB, Windows 11,
Node v24.22.1 (V8 JIT), one Node process per run, single-threaded unless
stated. Before every timing run the process list was checked for `node.exe`:
**none was running** (the reference ensemble had finished). The normal desktop
session was running; nothing else heavy was started by this study during
timings. The memory accounting in `stats.mjs` was not timed and is
deterministic.

**How Rust will differ (estimate, to be tested in phase 1).** The hot loop is
typed-array arithmetic with bounds checks, closures and function calls V8
inlines imperfectly; this study's `isAir` goes through a method call and three
index computations per voxel. A Rust implementation with the same algorithms,
`#[inline]` lookups and no bounds checks in the inner loop is typically 2 to 4
times faster than V8 on such code; I use **x2.5 to x4** for estimates. Rust
compiled to wasm32 typically runs at 1.3 to 2 times native time; the browser
estimates use that. These factors are my estimate, not a measurement, and the
first gate in section 6 exists to replace them with a number.

---

## 3. Alternatives considered (question 1)

Bytes for the 289 cm3 nest; "bits" is the 1-bit occupancy of the voxels the
form must store.

| Form | 0.2 mm | 0.5 mm | 1 mm | Random access | Verdict |
|---|---|---|---|---|---|
| Dense grid, whole world, 1 bit | 102 GB | 6.6 GB | 0.8 GB | 1 load | Rejected: size |
| Hashed 8^3 bricks, bits (+ ~24 B per hash entry) | 9.5 + 3.6 MB | 1.3 + 0.5 MB | 0.35 + 0.13 MB | hash + 1 load, 20 to 40 ns (estimate) | Same storage as chosen; rejected for lookup cost and iteration-order hazard |
| **Two-level direct directory, 8^3 bricks, bits (chosen)** | **9.5 + 6.6 MB** | **1.3 + 1.4 MB** | **0.35 + 0.4 MB** | 2 loads | **Kept** |
| Same, 4^3 bricks | 6.4 MB + 3.2 MB index | 0.6 + 0.3 | 0.14 + 0.07 | 2 loads | Smaller, but a trilinear sample stays inside one brick only 42% of the time against 67% for 8^3 |
| Same, 16^3 bricks | 17.2 MB | 3.1 MB | 1.0 MB | 2 loads | Rejected: 2x the bits for no gain |
| Same, 32^3 chunks (spec 01's `CHUNK`) | 38.5 MB | 8.3 MB | 2.6 MB | 2 loads | Rejected: 4x the bits; an i8 field would be 308 MB at 0.2 mm |
| VDB 5-4-3 (OpenVDB, NanoVDB) | about the chosen size + 17 KB per 128^3 internal node | | | 3 to 4 loads, cached accessor | The chosen form is VDB with its depth fixed for a bounded world; the library is not used |
| Sparse voxel octree | ~6.1 M nodes x 4 to 8 B = 24 to 49 MB (estimate) | | | ~14 dependent loads from the root | Rejected: larger than bricks and slow to query |
| Sparse voxel DAG | ~2 to 5 MB (estimate) | | | ~14 loads; edits need re-hashing | Rejected for the simulation; zstd gets the same size for snapshots |
| z-interval columns (u16 pairs) | 8.7 MB + column index | 1.4 MB + index | 0.34 MB + index | binary search per column; 9 columns for a 26-neighbourhood | Rejected: no smaller than bits, awkward neighbourhoods |
| Narrow-band SDF only (no bits) | ~86 MB | ~13 MB | ~4 MB | 1 to 2 loads | Kept as a **derived** layer, not the authority |
| SDF stored at 2x the occupancy spacing | ~11 MB at 0.2 mm (estimate) | | | 2 loads | Promising; a phase-1 experiment |

Notes on each.

**Dense.** Arithmetic in section 2.1.

**Hashed sparse bricks.** Memory is the same as the chosen form; what differs is
the lookup (a probe sequence and key comparison instead of two indexed loads)
and the hazard: anything that iterates a hash map can leak its order into the
model (section 5). With a bounded world a direct table is cheaper and has no
hash at all. Kept as the fallback if the world ever becomes unbounded.

**VDB.** OpenVDB's standard tree is `Tree4<float, 5, 4, 3>`: 8^3 leaves, 16^3
and 32^3 internal nodes, a root map, tiles for uniform regions, and value
accessors that cache the last path and are "about three times faster" than
descending from the root ([OpenVDB overview](https://www.openvdb.org/documentation/doxygen/overview.html);
Museth 2013, [ACM TOG 32(3)](https://researchr.org/publication/Museth13/bibtex)).
That design is right for this workload and the chosen layout is a reduced copy
of it: same 8^3 leaf, a single 64^3 internal level, a dense root because the
world is bounded, tiles as flags. OpenVDB itself is C++ (now Apache-2.0 since
release 12, [Phoronix](https://phoronix.com/news/ASF-OpenVDB-12.0)) and has no
browser path; linking it would add a C++ dependency to a Rust-and-wasm core
for a structure of a few hundred lines. NanoVDB's idea of a single linear,
pointer-free buffer is worth copying for GPU upload (section 9).

**Sparse voxel octrees.** Counted on the nest: 5.1 million non-empty 2^3
nodes, 0.80 million 4^3, 0.15 million 8^3, so about 6.1 million nodes; at 4 to
8 bytes per node (Laine & Karras keep a compact child descriptor per node,
[NVIDIA tech report NVR-2010-001](https://research.nvidia.com/publication/2010-02_efficient-sparse-voxel-octrees-analysis-extensions-and-implementation))
that is 24 to 49 MB, larger than the 9.5 MB of brick bits, because at 0.2 mm the
nest's bricks are half full and octrees only win on very sparse content. A
query descends about 14 levels (12,800 voxels is about 2^14), each a dependent
load. Rejected.

**Sparse voxel DAGs.** DAGs merge identical subtrees and reach large
compression on static scenes (Kämpe, Sintorn & Assarsson 2013,
[Chalmers](https://research.chalmers.se/en/publication/182658)). On this nest
the sharing is strong at small scale (802,671 non-empty 4^3 blocks contain only
63,125 distinct patterns, 12.7x) and weak at brick scale (148,055 air bricks,
103,516 distinct, 1.4x), so a DAG would be a few megabytes. Editing compressed
DAGs is possible (Careil, Billeter & Eisemann 2020,
[CGF 39(2)](https://diglib.eg.org/handle/10.1111/cgf13916)) but interactive
rather than real-time on the CPU by a later paper's account, and every query
pays the full descent. zstd on plain bricks gives 1.4 to 2.0 MB at 0.2 mm
(section 8), so the DAG's only advantage, size at rest, is already had.
Rejected.

**Interval columns.** 2.18 million vertical runs at 0.2 mm (4 bytes each with
u16 bounds) plus a column index: no smaller than the bits, and the
simple-point test and the distance field need 3D neighbourhoods that cut
across nine columns. Rejected.

**Narrow-band SDF as the authority.** Its sign is the occupancy, so it could
replace the bits, at nine times the memory, nine times the snapshot and with
quantisation in the authoritative state. Kept as a derived layer.

**Brick size.** 8^3: 512 bits is one 64-byte cache line; a trilinear sample's
2x2x2 corners fall in one brick with probability (7/8)^3 = 67% (4^3: 42%,
16^3: 82%); the bits cost 9.5 MB at 0.2 mm against 17 MB for 16^3 and 38 MB for
32^3, and the i8 field 86 MB against 138 MB and 308 MB. 8^3 is also VDB's leaf.
**Choose 8^3.**

**Per voxel.** One bit of occupancy everywhere stored. Two bits of material
only where a brick holds loose spoil, rock or glass (estimate: at most a fifth
of bricks, under 4 MB at 0.2 mm). One `i8` of distance in the derived layer.
Nothing else per voxel: dig age, use mark and occupancy history belong to the
surface (spec 07 already defines them on "patches"), so they go in the 1 mm
field grid, at 128 bytes per 4^3 field brick per field.

### Bytes per mature nest

Built up from the measured counts; the SDF line is measured (the size of the
fully computed field in `ants.mjs`), the rest is arithmetic on measured counts.

| Component | 0.2 mm | 0.5 mm | 1 mm |
|---|---|---|---|
| Occupancy bits (64 B per air brick) | 9.5 MB | 1.3 MB | 0.35 MB |
| Material plane (2 bits/voxel, ~20% of bricks, estimate) | 3.8 MB | 0.5 MB | 0.15 MB |
| Brick metadata (coordinates, flags, edit epoch; 16 B) | 2.8 MB | 0.4 MB | 0.12 MB |
| Directory: full-world top table + node tables | 12.6 + 6.1 MB | 0.8 + 1.4 MB | 0.1 + 0.4 MB |
| Distance field, i8, air + halo bricks (**measured**) | 85.6 MB | 12.9 MB | 3.8 MB |
| Surface fields, 4 x u16 at 1 mm in 4^3 bricks (17,277 bricks) | 8.8 MB | 8.8 MB | 8.8 MB |
| **Total** | **~130 MB** | **~26 MB** | **~14 MB** |

Ants (5,000 x about 200 bytes) add about 1 MB. Persisted state (bits,
material, fields, ants) is about 25 MB at 0.2 mm before compression; the
other 105 MB is derived and rebuilt on load.

---

## 4. The per-ant hot loop (question 2)

### 4.1 Stored field against on-demand queries

Measured, random query points near the ants, 200,000 queries:

| | 1 mm | 0.5 mm | 0.2 mm |
|---|---|---|---|
| Stored field: distance **and gradient**, trilinear | 51 ns | 61 ns | 82 ns |
| On demand: exact distance only, outward scan of the bits | 207 ns | 329 ns | 888 ns |

On demand is 4 to 11 times slower for the distance alone, and a gradient
needs at least four of them, so it is 15 to 40 times slower for what an ant
actually needs. **Store the field.**

### 4.2 Accuracy of the reconstructed surface

Measured (`sdfq.mjs`), points placed at a known distance from the wall of a
skewed tunnel of radius 1.25 mm and a spherical chamber of radius 3 mm, 4,000
points each; errors against the exact geometry. "Centre" is distance between
voxel centres minus half a voxel; "cube" is distance to the nearest voxel cube.

| Resolution | Distance error, mean / p95 | Normal error, one sample, mean / p95 | Normal, +-0.3 mm footprint, mean / p95 |
|---|---|---|---|
| 0.2 mm, centre | 0.02 to 0.04 / 0.05 to 0.07 mm | 10 to 13 / 19 to 24 deg | **4 to 7.5 / 8 to 15 deg** |
| 0.2 mm, cube | 0.04 to 0.08 / 0.07 to 0.12 mm | 15 to 18 / 30 to 33 deg | |
| 0.5 mm, centre | 0.05 to 0.06 / 0.14 to 0.15 mm | 16 to 21 / 31 to 39 deg | 10 to 11.5 / 19 to 23 deg |
| 1 mm, centre | 0.12 to 0.16 / 0.26 to 0.34 mm | 17 to 22 / 34 to 45 deg | 12 to 16 / 24 to 32 deg |

Ranges are over the two shapes and standing heights 0.2 and 0.35 mm.
Conclusions:

- Use the centre metric. Use the footprint normal; it costs four samples and
  is also closer to what six legs feel.
- At 0.2 mm the reconstruction is good to about a fifth of the body radius;
  at 0.5 mm the 95th-percentile distance error (0.15 mm) is a third of a 0.4 mm
  body radius, so "does she fit through this 1.7 mm gap" becomes noisy at
  0.5 mm. That, not memory or CPU, is the strongest argument for keeping a fine
  resolution for movement.
- A smooth surface reconstruction (Gibson's constrained surface nets,
  [MICCAI 1998](https://link.springer.com/chapter/10.1007/BFb0056277), or a
  mesh) would lower normal noise further at a higher cost; try it only if the
  phase-1 walker fails its corner tests.

### 4.3 Cost per ant per tick, measured

5,000 ants, 60% in the ten shallowest chambers and 40% anywhere, 600 ticks
after 300 of warm-up, field fully built:

| | 1 mm | 0.5 mm | 0.2 mm |
|---|---|---|---|
| Full kit, ns per ant-tick | 1,452 | 1,592 | 1,784 |
| Geometry only (10 samples, no antennae, contact, field), ns | 740 | 817 | 973 |
| 5,000 ants, ms per tick (full kit) | 7.3 | 8.0 | 8.9 |
| Ticks/s, one thread | 138 | 126 | 112 |
| Sim-days/s (840 ticks) | 0.16 | 0.15 | 0.13 |

The hot loop is **almost independent of resolution**: going from 1 mm to
0.2 mm (125 times the voxels) costs 23% per ant-tick, the effect of a working
set that grows from 4 to 86 MB of field. The remaining half of the full kit is
contact and fields, which do not depend on geometry resolution at all.

### 4.4 Cache layout and the 96 MB L3

- At 0.2 mm the field alone (86 MB) roughly fills the 96 MB L3 for one run; at
  0.5 mm (13 MB) six runs' fields fit together.
- Within a run the ants are where the brood is: 60% of them in ten chambers.
  Store bricks in the pool in the order they were created (spatially coherent,
  since digging is local) and, once per sim-day, optionally re-pack the pool in
  Morton order; never iterate the directory to find work.
- The field and the occupancy bits are separate pools: the hot loop never
  touches the bits; edits and topology never touch the field.
- Ensembles, measured in Node at 0.5 mm: one run 1,592 ns per ant-tick; 8
  concurrent runs 2,038 ns (+28%); 16 concurrent 2,607 ns (+64%). Aggregate
  throughput of 16 runs: 1,227 ticks/s, **9.7 times one run**, 1.46 sim-days/s.
  At 0.2 mm, 8 concurrent runs: 2,446 ns per ant-tick (+37% against one run's
  1,784), aggregate 654 ticks/s, 5.8 times one run (0.5 mm with 8 runs: +28%,
  6.2 times). The L3 penalty of 0.2 mm is real but modest at 8 runs; 16 runs at
  0.2 mm were not measured.

### 4.5 Per-ant caches that are exact

- **Resting ants.** "Social insect colonies generally have more than half their
  workers inactive at any given time" (Charbonneau, Sasaki & Dornhaus 2017,
  [PLOS ONE](https://pmc.ncbi.nlm.nih.gov/articles/PMC5587300)). Whether a v2
  ant rests is a rule question, not an engine one; but when a rule leaves her
  still, the engine re-uses her cached distance, normal and clearance as long as
  no brick within her body's reach has a newer edit epoch than her cache. This
  is exact and costs one epoch comparison. If half the colony rests, the
  geometry half of the hot loop halves.
- **Brick handle.** Each ant keeps the index of the brick under her and its
  neighbours' indices; most samples then skip the directory.
- **Nothing approximate.** No cache may change a result. Re-using a pose after
  an edit nearby, or sampling geometry every k ticks, would be a model change
  and must go through the convergence study if ever wanted.

### 4.6 Ticks per second and sim-days per second

Single run, 5,000 ants, estimates from the measured Node figures divided by
2.5 to 4 (section 2.4), plus 30 to 50% for behaviour, thermal and brood logic
not in the benchmark, plus edits (section 5.4):

| | 0.2 mm | 0.5 mm | 1 mm |
|---|---|---|---|
| Hot loop, ms/tick, Rust, estimate | 2.2 to 3.6 | 2.0 to 3.2 | 1.8 to 2.9 |
| Plus behaviour (+30 to 50%) and edits | 3.1 to 6.0 | 2.6 to 4.9 | 2.4 to 4.4 |
| Ticks/s | 165 to 320 | 205 to 385 | 230 to 420 |
| Sim-days/s | 0.2 to 0.38 | 0.24 to 0.46 | 0.27 to 0.5 |
| 15-year lifetime at 5,000 workers (4.6 M ticks) | 4.0 to 7.7 h | 3.3 to 6.2 h | 3.0 to 5.6 h |

Population is far below 5,000 for most of a lifetime, so a lifetime run is
roughly half these hours (estimate).

**Real-time viewing:** yes. 60 ticks/s is one motion-second per second; Node
alone does 112 ticks/s at 0.2 mm on one thread.

**Headless ensemble:** 16 runs on 16 threads gave 9.7 times one run in Node
at 0.5 mm, so a 16-run ensemble is about 2.3 to 4.5 sim-days/s aggregate
natively at 0.5 mm (estimate: 9.7 x 0.24 to 0.46). At 0.2 mm the per-run working set no longer
fits the L3 and the factor is lower (5.8 times with 8 runs against 6.2 at
0.5 mm, measured); estimate 8 to 9 times for 16 runs, so 1.5 to 3.5 sim-days/s.

**Parallelism inside one run** (plan 3.7, phase 8): the hot loop reads the
world and writes only the ant's own state, so it parallelises over ants with
rayon with no effect on results, provided every write to shared state (edits,
field deposits, pickups) is collected as an action and applied in a serial
phase sorted by ant id. Expect 4 to 6 times on 8 cores for a single viewer run
(estimate), which is what makes scrubbing and field-scale colonies practical.

**v1.x comparison.** v1.x ran about 17,000 ticks/s headless and 39,000 in Edge,
at its own (smaller) populations. v2 at 5,000 ants is 50 to 200 times slower
per tick, because every ant now
does 13 geometry samples in 3D instead of one cell test in 2D. That is the
price of the volume, and it is why ensembles must run at the coarsest
resolution the convergence study allows.

---

## 5. Edits (question 3)

### 5.1 Measured costs

Node, 2,000 pellets at random floor sites of the mature nest, per edit:

| | 1 mm | 0.5 mm | 0.2 mm |
|---|---|---|---|
| Voxels per 0.25 mm3 pellet | 0.25 (one voxel per 4 pellets) | 2 | 31.25 (31 used) |
| One (6,26) simple-point test | 0.60 us | 0.51 us | 0.56 us |
| Dig, topology and bits only | 50 us* | 69 us | 691 us |
| Fill, topology and bits only | 37 us* | 69 us | 849 us |
| Local exact SDF update (squared EDT over the box +-2R) | 33 us | 122 us | 948 us to 1.4 ms |
| Dig, total | 94 us* | 226 us | 2.1 ms |
| Fill, total | 88 us* | 222 us | 2.3 ms |
| Simple-point rejections per pellet | 0.02 dig, 0.01 fill | 0.01, 0 | 0.05, 0 |

\* at 1 mm one edit changes one voxel, i.e. four pellets' worth.

Most of the "bits only" time is this benchmark's naive choice of the next voxel
(a 7^3 scan per voxel, about 340,000 voxel reads per 0.2 mm pellet); a real
implementation keeps a frontier and pays the simple-point test (31 x 0.56 us
= 17 us in Node) and the bit flips. The SDF update is the real cost; it reads
the occupancy of a 31^3 box at 0.2 mm (R = 6 voxels each way, twice) and runs
three 1D passes. Estimate for Rust with word-level bit reads: 0.1 to 0.3 ms per
pellet at 0.2 mm, 20 to 40 us at 0.5 mm.

The brute-force alternative (scan of sorted offsets per voxel) took 4.7 ms per
pellet at 0.2 mm and 169 s to build the whole field; the separable transform
(Felzenszwalb & Huttenlocher, [Theory of Computing 8 (2012)](https://theoryofcomputing.org/articles/v008a019/abstract.txt))
is the one to use. Incremental wavefront methods (Lau, Sprunk & Burgard 2013,
`dynamicEDT3D`, [docs](https://docs.ros.org/en/api/dynamic_edt_3d/html);
Voxblox, [arXiv 1611.03631](https://arxiv.org/abs/1611.03631)) exist for large
bands and moving obstacles; with a 1.2 mm band a small box recomputed exactly
is simpler and, being integer, exactly reproducible.

### 5.2 How many edits per tick

289 cm3 is 1.16 million pellets of 0.25 mm3. If a colony reaches maturity in
about five sim-years (1,825 sim-days, 1.5 million ticks) that is about 0.75
pellets per tick on average, perhaps 5 in bursts after a population rise, and
the same again in spoil placement and settling on the mound (each dropped
pellet is another 31 voxels at 0.2 mm). Budget **2 pellet-edits per tick
average, 10 peak**.

At 0.2 mm in Rust that is 0.2 to 0.6 ms per tick average against 2.2 to 3.6 ms
of hot loop: 5 to 25% of the tick (estimate). At 0.5 mm, 1 to 4%. **This is
the main CPU cost that fine resolution adds.**

Spec 17's open question 1 (pellet volume against the time compression) can
multiply this. If digging runs at real rates with real 0.25 mm3 pellets, an
early colony digs 4 to 12 pellets per ant-hour (spec 17, *3D notes*); squeezed
into 14 motion-seconds per sim-day, that is tens of pellets per tick for a few
hundred ants. The engine can absorb about 10 per tick at 0.2 mm before edits
dominate; beyond that, 0.5 mm or a larger declared `PELLET_VOL`. The edit
budget should be part of that decision.

### 5.3 The topological test for a pellet-sized blob

- **Dig per voxel internally; the rule speaks in pellets.** A pellet is
  removed or placed as a sequence of single-voxel changes in a deterministic
  order (the face voxel with most air in its 26-neighbourhood, ties by a
  counter-based draw, never scan order, as spec 07 step 8 says). Removing
  simple points one at a time preserves topology at every step, so the whole
  sequence does; no blob-level test is needed. Removing several voxels at once
  would not be safe even if each is simple alone: that is the classic parallel
  thinning failure, which P-simple points and critical kernels exist to fix
  (Bertrand; Couprie & Bertrand,
  [critical kernels overview](https://perso.esiee.fr/~coupriem/ck/CK_overview.html)).
  Sequential is simpler and exact.
- **The test itself** is the two-component count of Bertrand & Malandain
  (1994, *Pattern Recognition Letters* 15(2):169-175, as cited in
  [US 6392653](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/6392653);
  related characterisations: [HAL 00338942](https://hal.archives-ouvertes.fr/hal-00338942)):
  solid in N26* forms one 26-component, and air in N18* forms one
  6-component 6-adjacent to the voxel. Measured 0.5 to 0.6 us in Node per test.
  A precomputed table of all 2^26 neighbourhoods would be 8 MiB, would fit in
  L3, and would make the test one load; at 0.56 us it would take 37 s to build
  in Node. Not needed at 2 pellets per tick; keep it as a phase-8 option.
- **Fills:** every voxel goes through the test (spec 08 step 10). A voxel that
  fails is skipped and the next candidate tried; if no candidate passes, the
  pellet stays loose (spec 08 step 7). Measured rejection is near zero at floor
  sites.
- **Digs:** adding air cannot disconnect air, so the air-side test is not
  needed for the plan's invariant. Digs that join two galleries make loops,
  which *L. niger* tunnels have ("branch and anastomose", note 11). The only
  topological hazard of a dig is the solid side: cutting the last link of a
  pillar or overhang leaves a floating lump of soil. Recommended: a dig voxel
  must keep the solid in its 26-neighbourhood as one component (the first half
  of the test), or the lump is converted to loose spoil and falls (spec 17
  step 10). Applying the full test to digs, as the brief describes, would
  forbid every anastomosis; spec 08 does not ask for it and should not.
- **Volume ledger.** Count volume in integer units of 0.001 mm3. A voxel is
  8 units at 0.2 mm, 125 at 0.5 mm, 1,000 at 1 mm, 15.625 at 0.25 mm (use
  1/64,000 mm3 units if 0.25 mm is adopted: 1,000 per voxel, 16,000 per
  pellet). A dig removes whole voxels until it has at least a pellet and the
  ant carries exactly what was removed; a fill site accumulates units and flips
  a voxel when it holds a voxel's worth (spec 08 step 7 already works this way).
  Mass balance is then exact at every resolution with no rounding rule.

### 5.4 Spoil settling

Settling is the same edit function with a move operation. Per dropped pellet,
31 voxels at 0.2 mm land on the pile and slide by a local repose rule; only
voxels on the surface of the pile and only those disturbed that tick are
examined (spec 17 *3D notes*). The interior of a pile is a run of uniform
spoil tiles at no cost. Estimate: tens of microseconds per settled pellet in
Rust; budgeted inside the 2-per-tick edit figure.

### 5.5 The connectivity invariant

- **By construction.** Digs cannot disconnect air. Fills are sequences of
  simple-point changes and cannot either. Only settling (spec 17 step 12, not
  tested) can.
- **Incremental check for settling.** Run the simple-point test on every air
  voxel that settling fills anyway (0.56 us). If it passes, connectivity is
  preserved. If it fails, search from the voxel's air neighbours for each other
  with a bounded bidirectional search (a few thousand voxels); if they reconnect,
  done; if the bound is hit, run a full flood fill and, if air was cut off,
  record the event (spec 08 open question 3 then decides whether "reachable or
  diggable through spoil" is the invariant).
- **Full flood fill, measured:** 1.38 s at 0.2 mm (36.1 million air voxels,
  38 ns per voxel in Node), 0.10 s at 0.5 mm, 17 ms at 1 mm; every air voxel
  of the synthetic nest was reached. With word-level operations on 64-bit rows
  of the bit bricks Rust should do the 0.2 mm nest in 0.1 to 0.3 s (estimate).
  Run it as an **observer check at every keyframe** and at the end of a run, not
  every tick or sample: with keyframes every 5 sim-days (13 to 25 s of run time
  at 0.2 mm) it is about 1% of run time.

---

## 6. Cutting cost without losing the science (question 4)

Where 0.2 mm is not wasteful:

- **Per-ant cost:** within 23% of 1 mm (measured). Coarsening barely helps
  the hot loop.
- **Memory:** 130 MB per run. Sixteen runs are 2 GB of 64 GB.
- **Surface quality:** the distance error at 0.5 mm is a third of a body
  radius (section 4.2), enough to make narrow-gap decisions noisy.

Where 0.2 mm is wasteful:

- **Edits:** a pellet is 31 voxels and its field update reads a 31^3 box;
  about ten times the cost at 0.5 mm; 5 to 25% of a tick at 0.2 mm.
- **Flood fills, snapshots, cache residency:** 14 times the flood fill,
  6 times the snapshot, and a field that fills the L3 on its own, which hurts
  ensembles (section 4.4).
- **Measurement:** the *L. niger* CT targets in note 11 were themselves
  measured at 0.45 mm pixels and 0.8 mm slices (García Ibarra 2024). Tunnel
  thickness, chamber thickness, void per worker and depth distribution can be
  compared with those targets from a 0.5 mm model at the resolution they were
  measured with. A 0.2 mm model resolves more than the data it is compared with.
- **The arena, undisturbed soil and pile interiors:** already free (implicit
  background and tiles); nothing to cut.

What each measurement needs (estimates):

| Quantity | Target range | Needs | Why |
|---|---|---|---|
| Void per worker | 0.04 to 0.08 cm3 | any resolution | the volume ledger is exact |
| Depth distribution | top 0.3 m, shafts to 0.7 m | 1 mm | centimetre-scale quantity |
| Chamber thickness | 4.4 to 7.6 mm | 0.5 mm (9 to 15 voxels) | measured by largest inscribed sphere on the field, sub-voxel |
| Tunnel width | 1.7 to 3.7 mm | 0.5 mm to compare with CT; 0.25 mm to claim it *emerges* | at 0.5 mm a 1.7 mm tunnel is 3.4 voxels, and whether a 0.8 mm-wide ant fits is noisy (section 4.2) |
| Topology (branching, loops) | dendritic, anastomosing | 0.5 mm | tunnels at least 3 voxels across |

Options weighed:

- **Adaptive resolution (fine near ants or surfaces).** The sparse store is
  already fine only at surfaces. Fine only near ants would mean resampling
  walls as ants come and go, which breaks the exact volume ledger and the
  topology guarantee. Rejected.
- **Idle regions.** Already free: nothing in the engine visits a brick unless
  an ant samples it or an edit touches it; scheduled field decay visits only
  field bricks (2 to 5 ms per sim-day in total, estimate).
- **Coarse geometry for movement, fine for measurement.** A walking field
  sampled at 0.4 mm from 0.2 mm occupancy is one eighth of the memory
  (86 to 11 MB) and should be more accurate than 0.5 mm voxels, because its
  distances are exact to the fine walls. Phase-1 experiment with a gate.
- **0.2 mm for viewing and measuring, ensembles coarser.** This is the plan's
  section 8 and the right policy. Make the ladder 1 / 0.5 / 0.25 mm so that each
  step halves the voxel (a cleaner convergence test), and the finest level is
  half the voxels of 0.2 mm.

**The cheapest design that still measures all four quantities:** ensembles at
0.5 mm with exact volume ledger, field-based thickness measurement and the
footprint normal; a matched subset at 0.25 mm to show tunnel width and
clearance-limited behaviour converge; 0.25 mm (or 0.2) for any run that is
watched or measured for architecture.

---

## 7. Determinism (question 5)

- **WebAssembly** limits nondeterminism to a short list: NaN bit patterns and
  NaN sign, relaxed SIMD, shared-memory races, resource exhaustion and host
  calls ([WebAssembly design, Nondeterminism](https://github.com/WebAssembly/design/blob/master/Nondeterminism.md)).
  Ordinary IEEE add, subtract, multiply, divide and sqrt are deterministic.
  So floats are usable in the model, with rules:
  - no `mul_add`/FMA anywhere in the model (a fused result differs from a
    separate multiply and add; LLVM fuses only when told to, so Rust code does
    not fuse unless it asks,
    [LLVM discussion](https://discourse.llvm.org/t/fp-contraction-fma-on-by-default/64975/4));
  - no relaxed-SIMD target feature;
  - every transcendental through one pure-Rust library (`libm`, the port of
    musl's libm, [rust-lang/libm](https://github.com/rust-lang/libm)); the
    plan already says this (3.7);
  - never store or branch on a NaN; assert finiteness (plan section 9 has the
    invariant);
  - no x87 targets (irrelevant for x86-64 and wasm32).
- **Integers for the world.** Occupancy, materials, the volume ledger, field
  values (fixed-point `u16`/`u32`) and the distance field (`i8`, computed from
  integer squared distances) are integers. Integer sums are associative, so a
  parallel field deposit gives the same answer in any order; a float sum would
  not.
- **Ant pose.** `f64` (or `f32`) position and heading are acceptable under the
  rules above. A fixed-point position (`i32` in 1/65,536 mm covers 32 m) is
  an alternative if a float rule is ever broken by a dependency; decide in
  phase 1 by the native-against-browser hash test.
- **Hash maps.** `std::collections::HashMap` is randomly seeded per map and
  iterates in arbitrary order ([Rust `RandomState`](https://doc.rust-lang.org/std/hash/struct.RandomState.html)).
  Worse for this project, the popular fast hasher `FxHasher` uses different
  constants on 32-bit and 64-bit targets ([rustc-hash source](https://docs.rs/rustc-hash/2.1.2/src/rustc_hash/lib.rs.html)),
  so even a fixed-seed map iterates differently in wasm32 and on x86-64. A
  native-versus-browser replay test would catch it, but late. Rule: no hash map
  is iterated anywhere in `formica-core` or `formica-rules`; the voxel store has
  no hash at all; the contact grid's hash is used only for lookup and its
  results are sorted by ant id before use.
- **Pool order.** The brick pool's order is creation order, which is
  deterministic given deterministic edits. Any pass that visits bricks
  (decay, stats) must produce results independent of order (integer ops) or
  visit in coordinate order.
- **Parallel updates.** Two-phase ticks: parallel read-only sense-and-decide;
  serial apply in ant-id order. Counter-based random numbers keyed by seed,
  entity, tick and stream (Philox, Salmon et al. SC'11,
  [PDF](https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf))
  make draws independent of thread count, as plan 3.7 says.
- **The derived field cache** is a pure function of occupancy; laziness and
  eviction cannot change results.
- **CI:** a state hash (bits, ledger, ant poses' bit patterns, field values)
  every N ticks, compared between the native build and wasm32 under Node or a
  headless browser.

---

## 8. Browser constraints (question 6)

- **Memory.** wasm32 linear memory reaches 4 GB on 64-bit browsers; memory64
  shipped in Chrome 133 and Firefox 134, with the JS API capping memories at
  16 GB and a slowdown of 10% to 2x from 64-bit pointers
  ([SpiderMonkey blog, Jan 2025](https://spidermonkey.dev/blog/2025/01/15/is-memory64-actually-worth-using.html));
  Safari lacks it ([caniuse](https://caniuse.com/wf-wasm-memory64)); and Rust's
  `wasm64-unknown-unknown` is not a stable target
  ([rustc platform support](https://doc.rust-lang.org/rustc/platform-support/wasm64-unknown-unknown.html)).
  A mature nest needs about 130 MB at 0.2 mm, so **wasm32 is enough, with
  room for a nest roughly 15 to 30 times larger** (a field-scale colony of tens
  of thousands of workers). Do not use memory64.
- **Threads.** Wasm threads need `SharedArrayBuffer`, which needs the page to
  be cross-origin isolated with `Cross-Origin-Opener-Policy: same-origin` and
  `Cross-Origin-Embedder-Policy: require-corp`
  ([Chrome developers](https://developer.chrome.com/blog/enabling-shared-array-buffer);
  [web.dev](https://web.dev/articles/coop-coep)). GitHub Pages cannot set
  headers; `coi-serviceworker` sets them from a service worker at the cost of
  one reload ([gzuidhof/coi-serviceworker](https://www.github.com/gzuidhof/coi-serviceworker)).
  `wasm-bindgen-rayon` gives rayon on Web Workers but needs a nightly toolchain
  with `build-std` and `+atomics,+bulk-memory`
  ([docs.rs](https://docs.rs/crate/wasm-bindgen-rayon/latest)). So: ship the
  browser build single-threaded first (it is real-time already), and treat
  threads as an optional fast path.
- **What fits:** single-threaded wasm at 85 to 250 ticks/s (estimate) runs a
  mature 5,000-worker nest at 1.4 to 4 times real time, about 0.1 to 0.3
  sim-days/s. Lifetime runs belong on the desktop; the browser plays recorded
  runs (keyframes plus replay) and runs live colonies interactively.
- **Data to the renderer** goes through the brick pool directly where memory is
  shared (plan section 10); otherwise dirty bricks are copied, at 64 bytes per
  brick, about 0.5 KB per tick at 2 pellets per tick.

---

## 9. Snapshots and storage (question 7)

Measured on the mature nest (occupancy bricks with coordinates, sorted by
coordinate, bit-packed; Node's built-in zstd and deflate):

| | 0.2 mm | 0.5 mm | 1 mm |
|---|---|---|---|
| Raw | 11.3 MB | 1.54 MB | 0.42 MB |
| zstd level 3 (time) | **2.02 MB** (25 ms) | 0.33 MB (5 ms) | 0.088 MB (3 ms) |
| zstd level 19 (time) | 1.39 MB (2.3 s) | 0.25 MB (0.25 s) | 0.071 MB (0.08 s) |
| deflate level 6 | 1.87 MB | 0.30 MB | 0.079 MB |

A keyframe also holds ants (about 1 MB raw), the material plane (sparse) and
the surface fields (8.8 MB raw `u16`, compressible; estimate 2 to 3 MB). It
never holds the distance field, which is rebuilt on load: by the separable
transform, about 90 million field voxels at 0.2 mm, estimate 1 to 3 s in Rust
on one thread, under 0.5 s on eight; or lazily as ants arrive.

Estimated keyframe: **about 5 MB at 0.2 mm, 3 MB at 0.5 mm** (fields
dominate at coarse resolution).

**Deltas.** Replay is deterministic, so the only thing a delta saves is
re-simulation time when scrubbing. Two forms:

- an action log (each dig, fill or settle: tick, ant id, site, voxel count),
  about 16 bytes per pellet, about 20 KB per sim-day;
- dirty bricks since the last keyframe, zstd-compressed: about 3,000 bricks
  per sim-day at 0.2 mm, roughly 60 KB per sim-day (estimate).

Policy: keyframe every 5 sim-days for watched runs (a scrub is at most 5
sim-days of replay, 13 to 25 s natively at 0.2 mm), every 100 sim-days or none
for ensemble runs, which keep statistics, not states. A 15-year watched run at
0.2 mm is then 1,095 keyframes x 5 MB, about **5.5 GB** (estimate); at 0.5 mm,
about 3.5 GB. Rust crates: `zstd` (libzstd, BSD licence) natively; for the
browser, `ruzstd` (pure Rust, MIT; decoder confirmed, encoder status not
checked in this session, [licenses.dev](https://licenses.dev/cargo/ruzstd/0.5.0))
or `lz4_flex` (MIT, pure Rust, [lib.rs](https://lib.rs/crates/lz4_flex)).

---

## 10. GPU (question 8)

**Rendering.** Upload the occupancy bricks and the directory, and ray-march
them: a DDA over the 64^3 nodes, then the 8^3 bricks, then voxels, in a compute
or fragment shader, with normals from a smoothed occupancy gradient computed in
the shader. This is the approach of brick-map and GVDB-style renderers (van
Wingerden 2015, [Utrecht thesis](https://studenttheses.uu.nl/handle/20.500.12932/20460);
Hoetzlein 2016, [HPG](https://diglib.eg.org/handle/10.2312/hpg20161197)).
Numbers: the bits are 9.5 MB at 0.2 mm and fit easily in WebGPU's guaranteed
128 MiB storage-binding and 256 MiB buffer limits ([MDN `GPUSupportedLimits`](https://developer.mozilla.org/en-US/docs/Web/API/GPUSupportedLimits));
an edit uploads a few 64-byte bricks.

- **Cutaway and slice plane:** a clip plane in the ray marcher; a slice is a 2D
  texture lookup into the same bricks.
- **Cast view:** the same march with the phases swapped: render air as the
  solid and soil as empty.
- **Meshing instead:** surface nets would make about one vertex per boundary
  cell, about 5.4 million vertices and 11 million triangles at 0.2 mm, about
  200 MB of vertex and index data (estimate), re-meshed per dirty chunk. Fine
  for a 5090, heavy for integrated GPUs in a browser. Keep meshing for export
  (casts to STL for comparison with real casts) using `fast-surface-nets`
  (MIT/Apache, [docs.rs](https://docs.rs/fast-surface-nets)).

**Simulation on the GPU.** The plan says no. The challenge: GPU integer
arithmetic is exact, so integer-only passes (field decay in fixed point, the
connectivity flood fill, the distance transform) could run on the GPU without
breaking determinism, whereas WGSL float arithmetic is not required to be
correctly rounded ([WebGPU CTS floating-point primer](https://kdab.searchfox.org/firefox-main/source/dom/webgpu/tests/cts/checkout/docs/fp_primer.md)).
But these passes are already small on the CPU (field decay 2 to 5 ms per
sim-day; flood fill only at keyframes), the hot loop is branchy per-ant code
with tiny working sets, and a GPU path would need to agree bit for bit between
native wgpu and browser WebGPU on different vendors. **Keep the model on the
CPU.** Use the GPU for observer work whose outputs never feed the model
(flood fills for the invariant at keyframes, thickness maps, casts), in
integer arithmetic, and for rendering.

---

## 11. Existing work and libraries (question 9)

| Item | Licence | Use? |
|---|---|---|
| OpenVDB / NanoVDB ([GitHub](https://github.com/AcademySoftwareFoundation/OpenVDB)) | Apache-2.0 since release 12 | Copy the design (8^3 leaves, tiles, accessors, NanoVDB's linear buffer); do not link: C++, no wasm path |
| `vdb-rs` ([docs.rs](https://docs.rs/vdb-rs)) | MIT | Reader only, no writer; not useful for export |
| GVDB ([NVIDIA](https://developer.nvidia.com/gvdb)) | BSD-3, later Apache-2.0 | CUDA only; read for rendering ideas |
| HashDAG (Careil et al., [code](https://www.Github.com/Phyronnaz/HashDAG)) | not checked | CUDA, static-scene oriented; avoid |
| `building-blocks` (archived) and its successors `ndshape`, `fast-surface-nets`, `block-mesh` ([block-mesh](https://github.com/bonsairobo/block-mesh-rs)) | `fast-surface-nets` and `block-mesh` MIT OR Apache-2.0; `ndshape` not checked | `fast-surface-nets` for mesh export; nothing for the core store |
| dynamicEDT3D (Lau et al.), Voxblox | open source (licences not checked here) | Algorithm references only; a small exact box update is simpler here |
| Felzenszwalb & Huttenlocher distance transform | paper, reference C++ | Implement in Rust (about 60 lines) |
| `libm` ([GitHub](https://github.com/rust-lang/libm)) | MIT OR Apache-2.0 | Yes, for every transcendental |
| `zstd`, `ruzstd`, `lz4_flex` | BSD; MIT; MIT | Snapshots |
| `rayon`, `wasm-bindgen-rayon` | MIT OR Apache-2.0 | Native threads now; browser threads optional |
| Philox / Random123 | BSD-style | Counter-based RNG (plan 3.7) |
| NetLogo "Surface Walking 3D" ([model](https://ccl.northwestern.edu/netlogo/models/SurfaceWalking3D)) | | A patch-adjacency surface walker; its own notes say it "fails for surfaces (or gaps in surfaces) that are only one patch wide", which is the argument for a distance field over patch adjacency |

**Voxel walking agents.** I found no published method for agents walking on
all surfaces of a sparse voxel volume that fits this workload; the nearest are
the NetLogo patch walker above and SDF-based character controllers in
animation. The footprint-normal SDF walker in `ants.mjs` is my own and is the
thing the phase-1 movement prototype must validate.

**Write, not adopt:** the store (directory, pool, bits, tiles), the edit
function with the simple-point test and the ledger, and the distance field
are each a few hundred lines of Rust with no dependency; every one is on the
determinism-critical path, which is the strongest reason not to import them.

---

## 12. Risks and unknowns, ranked

1. **Throughput is hours per lifetime, not minutes.** 0.2 to 0.46 sim-days/s
   per run natively at 5,000 workers (estimate from measured Node figures);
   v1.x did 20 to 46 sim-days/s. If the Rust factor is at the low end and
   behaviour is heavier than 50%, a 16-run lifetime ensemble at 0.2 mm takes
   more than a day. Mitigations: ensembles at 0.5 mm, exact resting-ant caching,
   intra-run parallelism, the convergence study. Gate in phase 1.
2. **Walking and sensing geometry.** Normal noise from binary voxels
   (measured, section 4.2) is acceptable only with the footprint average, and
   corners, thin walls and ceilings are untested. Worse: **antennal samples
   4.5 mm ahead (`SENS_D`) are longer than a tunnel is wide**; a straight-line
   point projected to the nearest surface can land in a neighbouring gallery
   through a 1 mm wall and read its trail. Spec 16 step 16 says "along the
   surface"; it must be a march along the surface (about three extra samples),
   not a projection, or the locality rule is broken by geometry.
3. **Edit rate is undecided.** The time-compression question in spec 17 can
   raise edits from 2 to tens per tick; at 0.2 mm each costs 0.1 to 0.3 ms
   (Rust estimate), so edits could overtake the hot loop.
4. **Native against browser replay.** Floats, hashers that differ between 32-
   and 64-bit targets, `libm`, and any dependency that uses FMA or relaxed SIMD.
   Mitigation: the rules in section 7 and a CI hash test from the first commit.
5. **Topology semantics.** The (6,26) test is exact for fills, but loops are
   unfillable forever (spec 08 *3D notes*), settling is untested, and digs must
   not be tested on the air side. If loops dominate the late nest, the ratchet
   problem may be geometric, not behavioural.
6. **Browser threads** require cross-origin isolation and nightly Rust; the
   single-threaded path must stay first-class.
7. **The synthetic nest.** Every memory figure scales with surface area, which
   depends on the tunnel-to-chamber mix assumed (40/60). A nest of only
   narrow tunnels would have about twice the area per volume. Memory budgets
   have a factor-of-two margin for this.
8. **Snapshot volume for long watched runs** (5.5 GB per lifetime at 0.2 mm).

---

## 13. Phase-1 prototype plan

Order, each with what is measured and a pass or fail number. All timings in
Rust, native, one thread unless stated, on the workstation with nothing else
running; the synthetic nest generator is ported so that numbers compare
directly with this study.

1. **Store and edits (first).** Background function; directory; 8^3 bit
   bricks; tiles; material plane; edit function with ledger; (6,26) test.
   - Property test: the test agrees with a brute-force component count
     before and after on 10^6 random 3^3 neighbourhoods, and the slab cases of
     spec 08 (a) to (c). Pass: zero disagreements.
   - Memory for the synthetic nest at 0.2 mm, bits + directory + metadata.
     Pass: under 40 MB.
   - Pellet dig and fill at 0.2 mm including the exact field update.
     Pass: under 0.3 ms mean.
   - Flood fill at 0.2 mm. Pass: under 0.5 s.
2. **Distance field and walker.** Field per brick, footprint normal, the
   clearance test, surface-marching antennae.
   - Accuracy on the tunnel, chamber and slab cases. Pass: distance p95 under
     0.08 mm and footprint normal p95 under 15 degrees at 0.2 mm.
   - Spec 16 acceptance: random-walk occupancy proportional to area within 10%
     in a closed cavity; a 0.6 mm gap never entered, a 1.2 mm gap entered.
   - Cost. Pass: geometry under 0.35 us per ant-tick; full kit under 0.7 us at
     0.2 mm.
   - Coarse walking field (0.4 mm samples from 0.2 mm bits): report accuracy
     and cost; adopt if within the accuracy gate.
3. **5,000-ant random-walk, random-dig world** (plan phase 1 exit).
   - Pass: at least 250 ticks/s at 0.2 mm and 300 at 0.5 mm, one thread.
   - Pass: at least 120 ticks/s in Chrome, wasm32, one Web Worker.
   - Pass: state hash identical native and wasm every 100 ticks over 100,000
     ticks, and identical with 1, 4 and 8 threads.
   - Pass: 8 threads at least 4 times one thread on a single run.
4. **Snapshots.** Pass: keyframe at 0.2 mm under 6 MB and written in under
   50 ms; load plus field rebuild under 2 s on 8 threads; replay from a
   keyframe reproduces the hash.
5. **Ensemble.** 16 concurrent runs. Pass: aggregate at least 3 sim-days/s
   at 0.5 mm; report the 0.2 mm figure and the L3 effect.
6. **Convergence pilot.** Walk statistics (speed, turning, coverage, encounter
   rate) at 1, 0.5 and 0.25 mm on the same seed (spec 16 *What should
   emerge*).

**If gates fail:** if 3 fails at 0.2 mm but passes at 0.5 mm, 0.5 mm becomes the
default for everything except watched and measured runs. If 2's accuracy
fails, try a constrained surface-net walking surface before a mesh. If 1's
edit gate fails, lazy invalidation (re-compute bricks on first query) before
anything else.

---

## 14. Changes recommended to the plan and specs (listed, not made)

1. **Spec 01 is out of date with the plan:** it still says `VOXEL_CM` 1 cm,
   `SOIL_DEPTH` 240 cm, `CHUNK` 32 voxels and "a chunk of one material is
   stored as that one value and expanded on its first edit". Update to
   millimetres, the 0.2 (or 0.25) mm default, 1 m of soil as in the brief, and
   storage as: analytic background, 8^3 bit bricks with tiles, derived
   distance field. Step 14's "invalidate surface adjacency for the chunk"
   becomes "re-compute the distance field within the band of the edit".
   *Note added on commit (2026-12-13): spec 01 was rewritten in parallel with
   this study and now uses millimetres, `GEOM_RES` 0.2 mm, `SOIL_DEPTH`
   1,000 mm, and leaves chunking to this study (`CHUNK`: "owned by the
   voxel-engine study"). The unit and depth parts of this item are done; the
   storage wording and step 14 still need this study's terms.*
2. **Plan 3.1:** add that occupancy is 1 bit per stored voxel and every other
   geometric quantity is derived; change the convergence ladder to 1 / 0.5 /
   0.25 mm (or record why 0.2 is kept); state that ensembles default to 0.5 mm
   pending convergence.
3. **Plan 3.2 and spec 16:** the surface is a narrow-band distance field from
   the voxels, with the normal averaged over the ant's footprint; standing
   height and `BODY_R` need values (head width 0.5 to 1.0 mm gives a radius of
   0.25 to 0.5 mm); antennal samples are taken by marching along the surface,
   not by projecting a straight-line point, because `SENS_D` (4.5 mm) exceeds
   tunnel width; resting ants re-use exact cached geometry.
4. **Specs 07, 08, 17: an integer volume ledger** (0.001 mm3 units, or
   1/64,000 mm3 at 0.25 mm), so a pellet is exact at every resolution;
   pellets execute as sequences of single-voxel edits.
5. **Spec 08:** the test applies to fills; digs apply only the solid-side half
   (no floating lumps), so anastomoses remain possible. Settling runs the
   test too and escalates to a bounded search and a recorded event when it
   fails (answers open question 3 operationally).
6. **Plan section 9, topology invariant:** guaranteed by construction for digs
   and fills; checked by the observer with a full flood fill at keyframes and
   run end, not on every sample.
7. **Plan 3.7:** add the determinism rules of section 7: no iterated hash map
   in model crates (and note that `FxHasher` differs between wasm32 and
   x86-64); no FMA or relaxed SIMD; integer fields; two-phase ticks; CI hash
   comparison native against wasm.
8. **Spec 17 open question 1** should carry the edit budget: about 10 pellet
   edits per tick at 0.2 mm before edits dominate the tick.
9. **Plan 10 (viewer):** the renderer ray-marches the bit bricks; meshing is
   for export. Cutaway, slice and cast views are modes of one ray marcher.
10. **Plan 13 and 14:** browser builds are wasm32, single-threaded first;
    memory64 is not needed; threads need cross-origin isolation and nightly
    Rust. Add the throughput figures of section 4.6 to the 0.2 mm risk row:
    hours per lifetime per run.
11. **Spec 07 open question 4 (dig duration)** interacts with risk 3; a dig
    duration lowers peak edit rate for free.

---

## 15. Sources

Found and read (in full, in part, or as a search summary, as noted in the
text) during this session.

- Museth K. (2013). VDB: High-resolution sparse volumes with dynamic topology. *ACM TOG* 32(3):27. https://researchr.org/publication/Museth13/bibtex
- OpenVDB documentation, overview (tree configuration, tiles, accessors). https://www.openvdb.org/documentation/doxygen/overview.html
- OpenVDB relicensing to Apache-2.0 (release 12). https://phoronix.com/news/ASF-OpenVDB-12.0 ; https://github.com/AcademySoftwareFoundation/OpenVDB
- Laine S., Karras T. (2010). Efficient Sparse Voxel Octrees: Analysis, Extensions, and Implementation. NVIDIA NVR-2010-001. https://research.nvidia.com/publication/2010-02_efficient-sparse-voxel-octrees-analysis-extensions-and-implementation
- Kämpe V., Sintorn E., Assarsson U. (2013). High resolution sparse voxel DAGs. *ACM TOG* 32(4). https://research.chalmers.se/en/publication/182658
- Careil V., Billeter M., Eisemann E. (2020). Interactively modifying compressed sparse voxel representations. *CGF* 39(2):111-119. https://diglib.eg.org/handle/10.1111/cgf13916 ; code https://www.Github.com/Phyronnaz/HashDAG
- Hoetzlein R. K. (2016). GVDB: Raytracing sparse voxel database structures on the GPU. HPG 2016. https://diglib.eg.org/handle/10.2312/hpg20161197 ; https://developer.nvidia.com/gvdb
- van Wingerden T. (2015). Real-time ray tracing and editing of large voxel scenes. MSc thesis, Utrecht. https://studenttheses.uu.nl/handle/20.500.12932/20460
- Felzenszwalb P. F., Huttenlocher D. P. (2012). Distance transforms of sampled functions. *Theory of Computing* 8:415-428. https://theoryofcomputing.org/articles/v008a019/abstract.txt
- Lau B., Sprunk C., Burgard W. (2013). Efficient grid-based spatial representations for robot navigation in dynamic environments. *RAS* 61(10). Library docs: https://docs.ros.org/en/api/dynamic_edt_3d/html
- Oleynikova H. et al. (2017). Voxblox: incremental 3D Euclidean signed distance fields. https://arxiv.org/abs/1611.03631
- Gibson S. F. F. (1998). Constrained elastic surface nets. MICCAI 1998. https://link.springer.com/chapter/10.1007/BFb0056277
- Bertrand G., Malandain G. (1994). A new characterization of three-dimensional simple points. *Pattern Recognition Letters* 15(2):169-175, as cited in https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/6392653 ; related: https://hal.archives-ouvertes.fr/hal-00338942
- Couprie M., Bertrand G., critical kernels and P-simple points. https://perso.esiee.fr/~coupriem/ck/CK_overview.html
- WebAssembly design, Nondeterminism. https://github.com/WebAssembly/design/blob/master/Nondeterminism.md
- SpiderMonkey team (2025). Is Memory64 actually worth using? https://spidermonkey.dev/blog/2025/01/15/is-memory64-actually-worth-using.html
- caniuse, WebAssembly Memory64. https://caniuse.com/wf-wasm-memory64
- Rust platform support, wasm64-unknown-unknown. https://doc.rust-lang.org/rustc/platform-support/wasm64-unknown-unknown.html
- Chrome developers, SharedArrayBuffer and cross-origin isolation. https://developer.chrome.com/blog/enabling-shared-array-buffer ; web.dev, COOP and COEP. https://web.dev/articles/coop-coep
- coi-serviceworker. https://www.github.com/gzuidhof/coi-serviceworker
- wasm-bindgen-rayon. https://docs.rs/crate/wasm-bindgen-rayon/latest
- MDN, GPUSupportedLimits. https://developer.mozilla.org/en-US/docs/Web/API/GPUSupportedLimits
- WebGPU CTS floating-point primer. https://kdab.searchfox.org/firefox-main/source/dom/webgpu/tests/cts/checkout/docs/fp_primer.md
- Rust `RandomState`. https://doc.rust-lang.org/std/hash/struct.RandomState.html
- rustc-hash 2.1.2 source (pointer-width-dependent constants). https://docs.rs/rustc-hash/2.1.2/src/rustc_hash/lib.rs.html
- LLVM discussion on FP contraction. https://discourse.llvm.org/t/fp-contraction-fma-on-by-default/64975/4
- rust-lang/libm. https://github.com/rust-lang/libm
- Salmon J. K., Moraes M. A., Dror R. O., Shaw D. E. (2011). Parallel random numbers: as easy as 1, 2, 3. SC'11. https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf
- fast-surface-nets. https://docs.rs/fast-surface-nets ; block-mesh. https://github.com/bonsairobo/block-mesh-rs
- vdb-rs. https://docs.rs/vdb-rs
- ruzstd licence. https://licenses.dev/cargo/ruzstd/0.5.0 ; lz4_flex. https://lib.rs/crates/lz4_flex
- Charbonneau D., Sasaki T., Dornhaus A. (2017). Who needs "lazy" workers? *PLOS ONE*. https://pmc.ncbi.nlm.nih.gov/articles/PMC5587300
- NetLogo, Surface Walking 3D. https://ccl.northwestern.edu/netlogo/models/SurfaceWalking3D

Project sources used for the workload: `docs/FORMICA2-PLAN.md`;
`spec/subsystems/01`, `07`, `08`, `16`, `17`; `spec/research/11`, `12`, `15`
(their own citations are not repeated here).
