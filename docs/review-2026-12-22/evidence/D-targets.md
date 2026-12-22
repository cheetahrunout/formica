# Review D: validation (targets, reference ensemble, compute)

Scripts are in `scripts/` with a `D-` prefix, outputs in `results/`:
`compute.py` / `D-compute.txt` (cost), `power.py` (power, false alarms),
`recompute.py`, `cyc.py`, `ratchet.py`, `d31.py` (reference recomputation), `lastegg.mjs`, `leshare.py` (last egg),
`qsol.mjs` (D16). No repository file was changed by this review.

**IDs.** Headings `## D1` to `## D16` are this review's findings. In the text, decision numbers of
`spec/OPEN-DECISIONS.md` that share the letter (D7, D14, D16, D20, D33, D46, D57...) mean the decision when they sit next to
a `Where`, "decision", "decided" or a clock/food/resolution statement; in the target table, D3 to D15 mean findings except
in "(D33, D34)", "selects D14" and "selects D20".

**Coverage of my own v1.9.2 runs.** Last-egg runs, 1,500 days: seeds 101 and 102 at 250, 300 and 365; seed 101 only at
450 and 550. Seeds 300/103, 300/104, 300/105, 300/20260828, 450/102 and 550/102 were stopped unfinished and give
nothing. Year 200 was not run. D16 runs: 3 seeds per arm, 700 days.

**Reproduction.** `summarise.py` on a copy regenerates `REFERENCE.md` byte for byte. My separate code reproduces, from
the raw TSVs: state-6 share 0.377, late 0.455, worst window 0.736; peak 544; emerged 1919; laid 4700; fills/dig 0.757;
brood order 216/231; lifetime intervals 195.0 x 180; mean workers 154.7; cells/ant 6.38 / 4.08 / 14.06. So the
arithmetic is right; D5-D9 are about what is averaged and how it is described.

---

## D1 | blocker | phase 3 | CONFIRMED (inventory from the file) / PLAUSIBLE (days: rest on throughput and population estimates)
**The target list has no compute budget, and as written it is not feasible at 5,000 workers.**
Where: spec/targets.md:43-47 (re-run rule), :341-351, :377-388, run types from :100; docs/FORMICA2-PLAN.md:422-437, :670; docs/VOXEL-ENGINE-STUDY.md:414-434, :905.

Problem: no document adds up the runs. My inventory is about 1,700 runs, 1.73 million sim-days, 3.2e11 ticks.

Assumptions:
- 180,000 ticks per sim-day; P3 = 1,100 days, LIFE = 6,666 days, TY = 1,500 days.
- Mean workers from the reference: P3 169, LIFE 154, TY 0.4 to 392 by year. Other populations scale these.
- Throughput: study's Node 126 ticks/s at 0.5 mm and 5,000 ants, x 1.6 to 2.25 for Rust (measured, supplied by the
  coordinator; I did not measure it), less 30-50% for behaviour (study :415) = **134 to 218 ticks/s** per run.
  The study assumed x2.5 to 4, hence its 205 to 385. Sixteen runs = 9.7 x one run (Node measurement), so
  6.5 to 10.6 million worker-ticks/s for the machine. Cost taken as linear in workers.
- One P3 S12 ensemble per named control. Where a target names a control without a run length I assumed P3.
- Not counted: re-runs after a bug, calibration sweeps other than `Q_GLASS0`, undecided branches, crashes.

Days on a 16-thread machine, all threads busy (multiply by 16/7 for thread-weeks):

| Phase | Runs | Sim-days | V: v1.9.2-like, peak 544 | H: honeydew ceiling, peak 1,320 | F: plan, peak 5,000 |
|---|---|---|---|---|---|
| 1, 3a | 204 | 10,860 | 0.1-0.2 | 0.1-0.2 | 0.1-0.2 |
| 3b | 228 | 93,840 | 3-6 | 8-13 | 30-49 |
| 3c | 228 | 250,800 | 9-15 | 21-34 | 78-127 |
| 3d | 132 | 145,200 | 5-8 | 12-20 | 45-74 |
| 3e | 210 | 93,252 | 4-6 | 8-13 | 29-48 |
| 3f | 102 | 94,200 | 3-6 | 8-13 | 29-47 |
| 3g | 132 | 145,200 | 5-8 | 12-20 | 45-74 |
| 3h | 312 | 429,600 | 15-25 | 36-58 | 132-215 |
| 3i | 60 | 66,720 | 2-3 | 4-6 | 13-21 |
| 5 | 84 | 396,108 | 13-21 | 30-50 | 113-184 |
| 6 | 6 | 6,600 | <1 | 1 | 2-5 |
| **All** | **1,698** | **1.73 M** | **60-98 days** | **139-228 days** | **515-843 days** |
| Worker-ticks | | | 5.5e13 | 1.3e14 | 4.7e14 |
| Thread-weeks | | | 140-220 | 320-520 | 1,180-1,930 |

Verdict: phases 1 and 3a are feasible at any size. V is feasible (9-14 weeks). H is marginal (20-33 weeks, with no
re-runs). F is not feasible (1.4-2.3 years). Largest items: about 46 control arms (36%), the thermal-year sweep (24%),
LIFE (17%). One bug found at 3h re-runs 3h and everything after it (:45-47): another 15-25 days (V) or 36-58 (H) for 3h alone.
At F a single lifetime takes 18-29 days alone and about 1.65 times that beside 15 others.

Two gates look unreachable on the same figures (PLAUSIBLE): the hot loop alone gives 202 to 284 ticks/s against the
"300 at 0.5 mm" pass (study :905), and 16 runs with behaviour give 1,300 to 2,115 against "at least 2,500" (plan :670).

Fix: (1) Add a §1.11 "Budget" to targets.md: runs, days, population and cost per step, recomputed when the engine is
measured. (2) Decide D46 and the standard population before phase 3 (D2). (3) Run full STD/SLAB ensembles at three
points only (after 3e, 3g and 3i), S6 at the other steps. (4) Run controls at S6 and branch them from saved P3 states
where the control acts late. (5) Replace TY by D3. (6) Drop the separate TY-by-cycles sweep (T-5-05 is REP).
A schedule of this kind (84 STD/OFF/SLAB runs, 12 CV-RES, 276 control runs at P3, 36 LIFE, colony TY at 200/250/365)
costs 23-37 days (V), 54-88 (H), 200-326 (F).
Effort M.

## D2 | high | phase 3 | PLAUSIBLE
**The standard population is undecided, and D46 may wait although it sets cost by up to 10x.**
Where: spec/OPEN-DECISIONS.md:30, :1028 and its "Decide" line; docs/FORMICA2-PLAN.md:422.
Problem: the plan costs 5,000 workers. The recommended food default D46(b) supports, per the coordinator's figure, 480 to
1,320 workers on honeydew. My own prey estimate agrees in order: ring 0.0422 m2 x 8.6 items/m2/day x 17.5 carries x 3
meals = 19 meals per day at clock rate 1, before the seasonal reduction.
Consequence: a 5,000-worker standard run may never occur, or occurs only after a food change that alters every target.
Fix: move D46 to "before phase 3" and state the standard population in §1.4. I recommend D46(b) with whatever population
results (about 500 to 1,300) as STD, and 5,000 as one flagship run, not an ensemble. Effort S.

## D3 | high | phase 3 | CONFIRMED (450 and 550 last-egg data: one seed)
**The dormancy sweep buys no statistical power; most of its targets restate one constant.**
Where: spec/targets.md:1216-1295; experiments/reference-v192/REFERENCE.md:81-86.
Evidence: all 3 v11 seeds have identical event histories at all six year lengths, so "3 seeds, 21 events" is one sample.
In the current build the steady-state onset temperatures are identical across seeds at 300, 365, 450 and 550. The clock
reads only season temperature and its own state. T-3h-02 admits it is "by construction"; T-3h-06 is too: if every interval is
`GLASS_LEN` and the colony locks 1:1, active fraction = 195/YEAR exactly. Over whole post-founding cycles I get 0.650,
0.534, 0.433, 0.355, equal to 195/YEAR. The "0.033 deviation at 365" (:1289) is the founding spell, which the metric excludes.
Consequence: S6 adds cost, not evidence; TY is about 24% of the budget.
Fix: run T-3h-02 to -06 in a queen-only fixture (queen, thermal field, fixed food, no workers), one run per year and
build in OFF, plus a few seeds in STD where depth varies. Keep colony runs only for population claims (200, 250, 365).
Mark T-3h-06 (entrained years) INV. Effort S.

## D4 | high | phase 3 | CONFIRMED (300 days: 2 seeds, 8 events; 250: 2 seeds, 6 events)
**The recorded reason for X2 is wrong at 300 days, and the proposed last-egg definition fails on v1.9.2 itself.**
Where: spec/OPEN-DECISIONS.md:109-111; spec/targets.md:1197-1201, :1207-1209; docs/HANDOFF.md §6.
Quote: "At years of 300 days and below the thermal stop had already ended laying before the flag flipped".
Evidence, last egg to flag, post-founding onsets:

| Year | Seeds | Gap, days | Onset temperature |
|---|---|---|---|
| 250 | 101, 102 | 16.3-18.5 (four events), 0.01 and 0.30 (two) | 9.0-9.3 C; 23.5 C |
| 300 | 101, 102 | 0.02-0.83 (all eight) | 11.8-12.0 C |
| 365 | 101, 102 | 0.06-0.35 (all six) | 18.2 C |
| 450 | 101 only | 0.11-0.23 (three) | 22.9 C |
| 550 | 101 only | 0.05, 0.15 | 24.8 C |

(Temperature is at the last egg.) At 300 the clock ended laying. The statement holds only for four of six events at 250.
Second fault: "a spell of no laying of at least 5 sim-days" also catches ordinary mid-season pauses. After founding,
only 19-33% of such spells contain the flag (365: 3 of 16 and 3 of 15). T-3h-01 asks for at least 0.8 at 365, 450 and 550.
Third fault: "clock if `dormant` was set when or before laying stopped" is never literally true; the last egg always
comes first.
Fix, replace X2(b) text: "Onset is the last egg before the no-laying spell that contains the `dormant` flag. It is the
clock's if the flag follows that egg within 2 sim-days, otherwise the thermal stop's." On my runs that gives share 1.0 at
300-550 and 0.33 at 250. Correct X2, HANDOFF §6, spec 12 and T-3h-01. Complete the owed re-measure (§1.10 item 1) on all
six seeds and year 200 with `lastegg.mjs`; it is minutes per run. Effort S.

## D5 | high | phase 3 | CONFIRMED
**summarise.py includes the founding spell in onset-to-onset; targets.md then calls the result unexplained.**
Where: experiments/reference-v192/summarise.py:145-147; REFERENCE.md:70, :79, :85; spec/targets.md:1267-1272, :1259-1260.
Problem: the loop skips `spell < 2`, but spell 2's `onToOn` is spell-2 onset minus spell-1 (founding) onset. REFERENCE.md
says "Spell 1 (the founding year) is excluded".

| Build, year | Published median | Spell >= 3 |
|---|---|---|
| current 200 | 368.5 | 383.5 (n=4) |
| current 250 | 385.0 | 375.0 (341-409) |
| current 300 / 365 / 450 | 300 / 365 / 450 | same, zero spread |
| current 550 | 508.0 (464-550) | **550.0, all 6 seeds** |
| v11 450 / 550 | 451 / 561.5 | 449.5 / 551 |

Consequence: "At 550 ... not entrained ... The 550 case is unexplained in the reference" is false. 550 entrains, as spec
12 already says, and T-3h-05 leaves it out of the pass rule.
Fix: `if num(row["onToOn"]) is not None and int(row["spell"]) >= 3:`; regenerate; correct T-3h-04 and T-3h-05 and
extend the rule to "every longer year to 550 entrains". Effort S.

## D6 | medium | phase 5 | CONFIRMED
**The ratchet that v2 "must not reproduce" depends on the estimator; by one reasonable choice v1.9.2 nearly passes.**
Where: spec/targets.md:1056-1064; summarise.py:80-88 (mean of per-sample ratios, population floor 10, no stop at queen death).

| Late / mid, per run | Median (range) | Runs at or below 2 |
|---|---|---|
| Mean of ratios, >= 10 workers (REF's method) | 3.59 (2.78-4.39) | 0 of 12 |
| Same, queen alive | 3.13 (1.99-4.39) | 1 of 12 |
| Total cells / total workers, >= 10 | 2.13 (1.57-2.77) | 4 of 12 |
| Same, queen alive | 2.05 (1.47-2.58) | 5 of 12 |
| Total / total, >= 50 workers | 1.76 (1.47-2.35) | 8 of 12 |

The quoted 3.45 is a ratio of two ensemble medians, not the per-run statistic the target defines. The late window also
includes the colony's collapse after the queen dies. The early 6.38 is the founding cavity over a few workers.
Fix: define T-3f-04 as "sum of open volume over sum of workers, samples with at least 50 workers and the queen alive",
quote v1.9.2 by that estimator (1.74), and set the band from it, or make the target REP. Effort S.

## D7 | medium | phase 3 | CONFIRMED
**Year 200 cannot be evaluated under the file's own exclusion rule.**
Where: spec/targets.md:140-143; :1264-1276.
Problem: runs with no worker are excluded, and more than 1 of 6 excluded "fails the gate". T-3h-05 needs failure at 200;
in v1.9.2, 4 of 6 seeds there never had a worker. Reproducing v1.9.2 fails the gate. REFERENCE.md's "6 seeds, 6 events" at 200 is 2 seeds.
Fix: "§1.6's exclusion does not apply where founding failure is the measured outcome (T-3a-04, T-3h-05 at 200, T-5-01)." Effort S.

## D8 | medium | phase 3 | CONFIRMED
**The all-must-pass gate rejects a correct model, and the convergence band is tighter than seed noise.**
Where: spec/targets.md:158 ("No correction for multiple testing is made"), :165-167, :341-344, :43.
Evidence (`power.py`):
- About 85 of the 129 targets are pass/fail on ensemble statistics (my count). If 40 were independent and each passed a
  correct model 95% of the time, all pass 13% of the time; at 90%, 1.5%. Targets are correlated, so these are guides.
- SIGN needs 10 of 12. If the true per-run probability is 0.8 it passes 56%; 0.9, 89%. The 6-of-6 form: 26% and 53%.
- PAIR power at effect 0.5 / 0.8 / 1.0 SD: n=12 0.47 / 0.80 / 0.93; n=6 0.26 / 0.49 / 0.65.
- EQV 0.9-1.11 on 6 seeds: resampling v1.9.2 against itself (unpaired) passes 0.71 for mean workers, 0.66 for emergence,
  0.61 for fills per dig. T-CV-04 applies this to every target, and a miss sends the ensemble to 0.25 mm.
  Seeds are nominally matched, but trajectories at two resolutions diverge, so unpaired is the realistic case (PLAUSIBLE).
Fix: name 10-15 primary targets that gate; the rest are reported with intervals. Allow one pre-registered confirmation
on a second fixed seed set for a primary target that misses. Use 0.8-1.25 for T-CV-04. Effort M.

## D9 | medium | phase 3 | CONFIRMED
**Several rules treat "not significant" or "interval includes the null" as evidence of no effect.**
Where: spec/targets.md:461-463 (T-3b-01 control), :1127-1128 (T-3g-02), :752-756 (T-3d-03), :770-773 (T-3d-04).
Problem: noise helps these pass. T-3g-02 fails a control at 0.501 if the interval is tight, though its band is 0.45-0.55.
T-3d-04 drops a sense because n=12 missed p<0.05, which happens about half the time for a 0.5 SD effect.
Fix: require the 95% interval to lie inside a stated equivalence band (T-3g-02: inside 0.45-0.55; T-3d-04: both ratios inside 0.9-1.11). Effort S.

## D10 | high | phase 3 | CONFIRMED (dose) / PLAUSIBLE (that no death occurs)
**The HUNGER fixture barely makes anyone hungry.**
Where: spec/targets.md:457-486, :693-696; spec/subsystems/05-trophallaxis-and-nutrition.md:321 ("a full crop lasts 56 metabolic days").
Arithmetic: 0.018 crop/day x 7 days = 0.126 crop at activity 1. A full fat reserve then lasts 89 days (spec 14:262). The
four levels 0, 1, 3, 7 days therefore span about 13% of a crop.
Consequence: T-3b-03 requires a starvation death "in every run of that arm" and can hardly fire. T-3b-01, T-3b-02 and
T-3c-17 look for a response over almost no dose, with four points per run.
Fix: withhold food for 0, 20, 60 and 150 metabolic days, or set crop and fat at fixture start (crop 1 / 0.5 / 0.1 / 0,
fat 0). Effort S.

## D11 | high | phase 3 | CONFIRMED
**Many targets gate at a step before the mechanism they measure exists.**
Where: spec/targets.md:457 (3b on "STD colonies of P3 age"), :502, :622, :677, :685, :693, :785, :165-167.
Problem: 3b needs three-year colonies, but foraging arrives at 3c, larval demand at 3d, digging at 3e, dormancy at 3h and
death at 3i. Cold-season targets T-3c-10 and T-3c-15 precede dormancy; T-3c-16 needs lifetimes; T-3d-06 needs LIFE.
Consequence: the gate rule "every pass/fail target with that gate passes ... at STD" cannot be met at 3b to 3g.
Fix: add an "Evaluable from" field, gate each target at that step, and give 3b-3d declared fixtures (fixed worker number, given food). Effort M.

## D12 | medium | phase 3 | CONFIRMED (text) / PLAUSIBLE (that they will fail)
**Targets that a correct model can miss, or that compare the model with itself.**
- **T-3e-10** (:949-963): state-6 time per pellet *dug*, post/pre at most 2. After the peak few pellets are dug while
  relays of old spoil continue, so the ratio grows without a defect. In v1.9.2 this estimator varies with the window edge alone
  (pre-peak 15.7 against 23.9 worker-days). Use time per carry bout (T-3e-09).
- **T-3e-09** (:933-946): the 1.5% follows from the exponential hazard. It is a code check; mark it INV.
- **T-3e-07** (:904-912): the expected rate ratio is the model's own `activity` ratio, about 2.41. The cited 0.49 eV gives
  exp(0.49/k x (1/288.15 - 1/303.15)) = 2.65. Judge against 2.65 +/-20%. "LAYER-like 3D fixture" is not defined in §1.5.
- **T-3c-01** (:518-528): at most 5 e-foldings. A saturated trail (`TRAIL_MAX` 1.44) takes ln(1.44/0.0032) = 6.1 to
  reach `TRAIL_LOST`. Raise the upper bound to 7, or start from the measured density.
- **T-CV-03** (:324-330): expects a half-time of "about 0.4 to 0.5 sim-days" at the 3,000 clock. The 86,400 value for 300
  workers is 8.8 h = 0.367 day, so the 1.25 limit is 0.458: half the expected range fails. A forced step to 86,400
  multiplies ticks by 28.8. Decide beforehand what a failure changes.
- **T-3e-08** (:916-920): the control's closures never end, so durations are censored and Wilcoxon is undefined. Compare
  the share still open after 1 sim-day.
Effort S each.

## D13 | medium | phase 1 | CONFIRMED (T-1-03, T-1-05) / PLAUSIBLE (T-1-01)
**Phase 1 targets that cannot be judged as written.**
- **T-1-03** (:222-229): tunnels of 0.8 and 1.2 mm against a body 0.94 mm across, "ALL", at 0.5 mm voxels. These are
  1.6 and 2.4 voxels wide; a voxelised 0.8 mm tunnel can be 0.5 or 1.0 mm. Fix: at 0.5 mm test 0.5 and 2 mm only; keep 0.8 and 1.2 for 0.25 mm.
- **T-1-05** (:239-244): `SLOPE_SLOW_K` is set "from the 60 degree result" (spec/subsystems/16-*.md:221), the same datum.
  Mark it calibration (§1.2) and validate at 30 and 45 degrees.
- **T-1-01** (:205-211): +/-5% on *every* patch with 10,000 samples. Samples along a walk are autocorrelated; with an
  effective count of 1,000 the SD is 3.2% and some patch among hundreds will miss. State the effective count, or use 95% of patches.
Effort S.

## D14 | high | before phase 1 starts | CONFIRMED
**The freeze is declared elsewhere but not in the file.**
Where: spec/targets.md:8 ("Status: **draft for the close of phase 0.**"), :30-31 ("*(to be filled at phase-0 close)*");
against CHANGELOG.md:40, docs/HANDOFF.md:7, docs/FORMICA2-PLAN.md:780-781 ("frozen at the close of phase 0").
Also: §17 lists 24 open decisions touching about 37 targets. §1.1(3) says all are due before phase 3 and are chosen
"before any phase-3 output exists". D24, D25 and D35 are in the "can wait" group (OPEN-DECISIONS.md:30), and D14, D20 and D41 are to be
decided *by* phase-3 targets (targets.md:1609-1629), so the target selects the model it then validates. The three owed v1.9.2 runs (§1.10) are not in the repository.
Fix: no v2 output exists, so repair now: apply D3-D13 as a dated §18 entry, set the status to frozen, record the hash.
Mark targets that choose a branch as "selection", not validation. Effort S.

## D15 | medium | before phase 3 | CONFIRMED (v1.9.2; 3 seeds per arm, 700 days)
**Decision D16 (spec/OPEN-DECISIONS.md) is answered: larval contact never sends out a protein forager in v1.9.2.**
Where: spec/OPEN-DECISIONS.md:637-650; spec/targets.md:192-196.
Evidence: with `QSOLICIT_GAIN = 0`, 0 protein trips in all three seeds; highest drive 0.010-0.014 against a trigger of
0.75; mean workers 15-22. With the default 0.12: 804, 944 and 881 trips; mean workers 93-152.
Consequence: only the queen's begging mobilises protein foraging. "Larval hunger propagates nurse by nurse" is not what v1.9.2 does.
Fix: record as decided under option (a); correct the Field Manual and any repeat of the claim; T-3d-02 must not cite v1.9.2 as having this route. Effort S.

## D16 | low | later | CONFIRMED
**Smaller bookkeeping faults in REFERENCE.md.**
- "Queen death 5881 (5881 to 5881)" is 11 runs. Seed 111 ended with her death (day 5878.6) and is dropped silently.
- "Run length" is the last 10-day sample (6661), not the true end (6666).
- Queen active fraction at 365 (0.567) includes the founding spell and part cycles; 0.534 without them.
- Peak workers is a single 10-day sample; the highest 100-day mean is about 506.
- "at least 50 of each stage" counts repeated observations of the same items over about 20 samples (2 to 3 items at a
  time), not 50 items. Only about 20 of 67 windows per run qualify. T-3g-03 inherits the wording.
Fix: add n to every row and state these definitions. Effort S.

---

## Target-by-target verdict (129)
"OK" = the metric can be coded, the rule can fail, and S12/S6 is reasonable. Cost is by step in D1.

| Targets | Verdict |
|---|---|
| T-INV-01..18 | OK; run in every arm, little extra cost |
| T-1-02, -04, -06, -07, T-CV-06 | OK. T-1-04 is nearly by construction (no up/down term in the rule) |
| T-1-01, -03, -05 | D13 |
| T-CV-01, -02, -05, -07, -08 | Codable. T-CV-08 doubles each step's cost |
| T-CV-03 | D12. T-CV-04: D8 |
| T-3a-01..05 | OK; cheap. T-3a-03 is calibration; T-3a-04 needs D7's exemption |
| T-3b-01, -02, -03 | D10, D9, D11 |
| T-3b-04, -05, -06 | Codable; not at 3b (D11) |
| T-3c-01 | D12 |
| T-3c-02..09, -12, -13, -14, -18 | Codable; -02, -04 and -07..09 depend on open decisions |
| T-3c-10, -11, -15, -16, -17, -19 | Codable; evaluable only later (D11); -17 also D10 |
| T-3d-01, -02, -05, -07 | OK; -02 see D15 |
| T-3d-03, -04 | D9. T-3d-06: D11 |
| T-3e-01..06, -11..15 | Codable; -01, -04 and -06 may become selection criteria (D33, D34) |
| T-3e-07, -08, -09, -10 | D12 |
| T-3f-01, -02, -05, -06, -07 | Codable; -01 by branch; -05 also selects D14 |
| T-3f-03 | v1.9.2 may pass (the file says so). "Lasting at least 200 days" has no end after the all-time peak; define one |
| T-3f-04 | D6 |
| T-3g-01, -03..08 | OK; -03 see D16. T-3g-02: D9 |
| T-3h-01 | D4. T-3h-02, -03, -04, -06: D3. T-3h-05: D5, D7 |
| T-3h-07..11 | Codable; -07 also selects D20 |
| T-3i-01..04 | Codable; -02..04 by branch |
| T-5-01..04 | Codable; LIFE cost |
| T-5-05 | REP; drop or shrink (D1) |
| T-6-01..09 | Codable; COLUMN fixture lacks a stated clock, food regime and queen phase, and 100 days can cross a dormancy onset |

Checked against the notes and found consistent: note 01 (47 min, about 70%), 02 (about 5%), 05 (head widths, 75 workers),
11/13 (half-times, area per ant, volumes), 12, 15, 18 (0.025, 0.11, 0.029).

## What was read
- **In full:** BRIEF.md; spec/targets.md, lessons.md, OPEN-DECISIONS.md, README.md; docs/HANDOFF.md; REFERENCE.md,
  run-all.sh, run-lifetime.mjs, summarise.py; probe-v192-thermal-year.js; plan sections 2, 3, 7, 8, 9, 13-15; notes 11 and 13.
- **Skimmed (search or sections):** VOXEL-ENGINE-STUDY 4.3-4.6 and the pass list; specs 04, 05, 06, 07, 08, 10, 12, 14-17;
  notes 01, 02, 05, 12, 15, 16, 18 for cited values; harness.mjs, formica.html, parameters.toml, CHANGELOG.md.
- **Not read:** specs 01-03, 09, 11, 13, 18, 19 (seen only through targets and decisions); notes 03, 04, 06, 07, 14, 17,
  19; plan sections 4-6 and 10-12.
