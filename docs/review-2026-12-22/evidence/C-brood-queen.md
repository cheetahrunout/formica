# Review C — brood, queen, dormancy, stores

Scripts (in `scripts/`), all throwaway, none touches the repo:
- `C-founding.py`, `C-founding2.py`: the v2 founding rules (docs 09, 11, 12, 13) integrated for a lone queen. Best case: every item always in contact, no lost ticks. 5–8 seeds.
- `C-v1-founding.mjs`: frozen v1.9.2 through `harness.mjs`, for validation.
- `C-clock.py`, `C-gate.py`: the sand-glass and the thermal gate with NO ants.
- `C-depth.py`: temperature, activity, degree-days, laying gap by depth.
- `C-eggtrap.py`, `C-eggtrap-fix.py`: single eggs followed through the written clock rules.

Validation: with v1.9.2's rules put into the founding script, first eclosion is 44.6 / 31.3 / 33.9 d (20 C ambient / 24 C ambient / seasonal) with 14–19 workers. Real v1.9.2 gives 45–47 / 31–32 / 35–37 d and 11–12 / 13–18 / 15–16 emerged by day 60. The script's day is right to ~2 d; its cohort is up to ~40% optimistic. Read cohort sizes below as upper estimates.

## Answers to the four questions

**(a) Does founding work?** Timing yes, size undetermined.
- First worker at 20 / 24 C local: 55.9 / 36.8 d. Seasonal at 25 mm: 35.2 d. All inside 28–70 d. A donorless queen's stores last to about day 150 / 114, so she does not starve first.
- Cohort size depends on a parameter with no value and on a rule bug (C1, C2): 0–1 workers to 13.

**(b) Does the wave break calibrations?** Not chilling or the wake trigger (they read `T_season`). Not founding (25 mm: 9.2–27.0 C with it, 9.1–27.1 without). It lengthens the spring laying gap at depth (C9). The larger shift is not the wave but the move from ambient to local activity (C8).

**(c) Do the budgets close in one currency?** No: C2, C3, C4.

**(d) Are the dormancy targets falsifiable?** Mostly not: C5.

---

## Findings

### C1 | high | needed by phase 3 (3a/3d) | CONFIRMED (text); size of effect from script
**An unfed larva's hunger freezes at the stall, so she can never starve.**
Where: `spec/subsystems/06-larval-demand-and-fetch.md:124-126`; `spec/subsystems/09-brood-development.md:128-132`; `09:140ff` (rule 11); `spec/subsystems/13-larval-diapause.md:101-102`; `spec/targets.md:775` (T-3d-05).
- Doc 06: hunger "rises with development: `LARVA_HUNGER_PER_DD` per degree-day **accumulated** (document 09)". Doc 09 rule 5: "While `hunger >= LARVA_STALL` the larva **accumulates nothing**."
- So hunger stops at 1.0. Rule 6 needs `LARVA_STARVE` = 6.0. Outside diapause it is unreachable; inside, the drain adds about 0.7 a winter.
- Consequence: a neglected larva neither grows nor dies. This is the v1.7 immortal-brood fault. Only `BROOD_STAGE_MAX` would remove it, which has no value and "should never fire". The larval-death half of T-3d-05 passes vacuously (0 ≤ 2 × 0).
- v1.9.2 accrued hunger whether or not stalled (`formica.html:1958`).
- Fix: doc 06 rule 1: "`LARVA_HUNGER_PER_DD` per degree-day **experienced** (`degree_days(T_local, LTT[1])·dt`), stalled or not, not in diapause." Add a fire counter for rule 6 and a unit test: an unfed larva at 24 C reaches 6.0 after 6.0/0.023 = 261 DD = 20 d.
- **The fix breaks founding at current values, so do both together.** With hunger repaired and `Q_CANNIB_EFF` 1: 20 C local gives 1, 0, 0, 0, 2 workers over five seeds; 24 C gives 3–7. `Q_MEAL_CROP` 0.015 restores 16–17 at both temperatures.
Effort: S (text), M (re-tune at 3a).

### C2 | high | phase 3 (3a) | CONFIRMED (no value); PLAUSIBLE (exact cohort sizes)
**Founding outcome is set by `Q_CANNIB_EFF`, which has no value, and by an item "content" that is not defined.**
Where: `spec/subsystems/11-queen.md:204-206` (step 10); `spec/parameters.toml:4155-4162`; `11:182-185` (step 3).
- Registry: `v2_pending = "at most 1; value to be set"`; "v1.x implied 2.4".
- v1.9.2 raises about 15 workers because eating an egg returned 0.030 for an egg costing 0.0125. Real run at 24 C: 46–47 laid, 28–29 eaten. v2 correctly forbids that. It also moves her upkeep onto the crop, where it competes with larval food.
- Script, rules as written, workers by +30 d (20 C / 24 C local):

| `Q_CANNIB_EFF` | 20 C | 24 C |
|---|---|---|
| 0 | 0,1,0,0,0 | 0,0,0,0,1 |
| 0.5 | 6–8 | 6–8 |
| 1.0 | 8–12 | 13 |
| v1.x (2.4 equivalent) | 16–18 | 17–19 |

- With upkeep paid from fat (v1.x), eff 1 gives 13–14 at 20 C.
- "The item's content" is undefined for a larva: its egg only, or the egg plus the meals fed to it? The script assumed the second.
- Fix: define content = `Q_EGG_FAT` (in crop units) + meals received × `Q_MEAL_CROP`. Set the default `Q_CANNIB_EFF` = 1 for conservation, sweep 0.5–1. Tune `Q_MEAL_CROP` against a cohort-size target (C7) after C1. Add a *basal from fat while founding* variant.
Effort: M.

### C3 | high | phase 3 (deadline is wrong) | CONFIRMED (text and arithmetic)
**D26 (one currency) is filed "can wait", but step 3a cannot be built without it, and its recommended option changes founding.**
Where: `spec/OPEN-DECISIONS.md:30` and `:785-798`; `11:151` ("All three stores are in one currency"), `11:189-190` (crop to fat "one for one"), `11:180`; `spec/subsystems/14-overwintering-and-fat.md:253-255`.
- Steps 2, 3, 5 and 10 move muscle, crop and fat 1:1. D26(a) says 1 fat = 4 crop. Doc 14 already uses 4:1 ("her 4 at founding").
- `Q_MEAL_CROP` 0.0207 was derived in founding units. Under 4:1 it is either 4× too cheap or must become 0.083.
- Script at 20 / 24 C under 4:1: meal left at 0.0207 gives 16–21 / 21–22 workers; meal 0.083 gives 0–1 / 0–1.
- D26's own text says "but X1 needs it"; X1 is due before phase 3.
- Fix: move D26 to "before phase 3", decide with X1. If (a), store everything in crop units: `Q_FAT0` 4.0, `Q_MUSCLE0` 2.2, `Q_BASAL` 0.024, `Q_EGG_FAT` 0.05, `Q_LAY_FAT_FLOOR` 1.2, step 5 one for one; re-derive `Q_CANNIB_AT`, `Q_FAT_REGAIN`; tune `Q_MEAL_CROP` last.
Effort: S to decide, M to re-derive.

### C4 | high | phase 3 (3a) | CONFIRMED
**The protein invariant fails on the first larval meal of every run.**
Where: `spec/targets.md:275` (T-INV-03: "meals arrived = carried + lying + eaten + rotted (+ spoiled), every sample"); `06:322-326` ("A meal is created by butchering prey … or by a trophic egg being laid"); `11:200-203` (step 9).
- Step 9 credits a larva one `LARVA_MEAL` paid from queen **crop**. No meal item exists and "arrived" has no term for it. The residual is minus one per queen feeding.
- It also turns sugar into protein: once muscle is gone, crop refilled by any other route would still buy protein growth.
- A trophic egg costs 0.0125 fat but is worth a whole 0.0207 meal to a larva, while the queen eating it gets at most 0.0125. That gains matter by routing.
- Fix: add named terms: `meals_from_queen_reserve` (source) and `trophic_eggs_laid`. T-INV-03 becomes *butchered + queen reserve + trophic laid = carried + lying + eaten + rotted + spoiled*. Debit the reserve from a queen protein store = muscle + egg refunds, not from general crop. Price a trophic egg at one meal (`Q_EGG_FAT` for trophic eggs = one meal's content) or credit `content / Q_MEAL_CROP` of a meal.
Effort: M.

### C5 | high | phase 3 (3h exit criterion; and the 2.0 claim) | CONFIRMED (script)
**Step 3h's exit criterion, the double dissociation, is arithmetic of the parameters. A program with no ants passes it.**
Where: `docs/FORMICA2-PLAN.md` phase-3 table, row 3h; `spec/targets.md:1216-1296` (T-3h-02 to T-3h-06), especially T-3h-02's "it is not evidence of an endogenous clock. T-3h-01, T-3h-03 and T-3h-04 are."
- `C-clock.py` integrates only `GLASS_LEN`, `CHILL_*`, `WAKE_T` and the ambient cosine. Medians against REFERENCE.md:

| Year | onset C, no ants | onset C, REF | onset-to-onset, no ants | REF |
|---|---|---|---|---|
| 250 | 23.46 / 7.33 (bimodal) | 7.28 (to 23.41) | 383 | 385 |
| 300 | 11.82 | 11.66 | 300 | 300 |
| 365 | 18.18 | 18.19 | 365 | 365 |
| 450 | 22.93 | 22.89 | 450 | 450 |
| 550 | 24.83 | 24.81 | 505.6 [461, 550] | 508 [464–550] |

- The control is arithmetic too. Days per year with ambient ≥ 10 C are 146, 183, 220, 267, 330, 403; v1.1's measured intervals are 141, 184, 218, 268, 329, 392.5.
- So T-3h-03 compares two hard-coded rules. T-3h-01 is also fixed: at clock onset in 365/450/550-day years ambient is 18–25 C and soil at every depth is above the 14 C gate, so the share is 100%. T-3h-05 and T-3h-06 follow from the same integration.
- T-3h-05 calls the 550-day case "unexplained". It is explained: the first spell's phase is still settling (461 d, then 550). It is a transient of a 1,500-day run, not a failure to entrain.
- Fix: (1) move T-3h-01 to T-3h-06 to Kind INV/regression, with `C-clock.py`'s numbers as the expected values (they do test the build). (2) Correct T-3h-02's sentence and drop "unexplained". (3) Change row 3h's exit to targets that can fail: T-3h-08 (cohort overwinters, resumption by depth), T-3h-07 after C6, T-3h-10, and one new target: at 200/250 days, whether the *colony* persists, and worker survival over winter. (4) A test of the clock hypothesis itself needs outside data, e.g. an onset measured in *L. niger* at constant temperature and photoperiod. If no source is found, say the clock is an assumption.
Effort: S.

### C6 | high | phase 3 (3h) | CONFIRMED (rule text and single-egg integration)
**Eggs that overwinter hatch already past the halt and lose a whole extra year.**
Where: `13:88-93` (steps 2–3), `13:97-100` (steps 6–7); `spec/targets.md:1298-1311` (T-3h-07: "zero cohorts needing two winters", rule ALL).
- `glass` runs in eggs all winter, but `chill` accrues and `glass` resets only while `diap`, and only larvae get `diap`. An egg too cold to hatch before winter hatches in spring with glass ~300 > 148.2, halts on its first tick, and must chill 55 units through a summer at 0.10–0.3 a day.
- Example at 25 mm: laid day 69, hatches and halts day 220, wakes day **587**, adult day 637.
- Share of eggs laid from day 20 to her stop in the founding year that need two winters: 14 of 38 lay-days at 25 mm (from day 69 on), 15 of 31 at 0.2 m, 16 of 43 at 1 m. At 25 mm that is about 36% of laying between days 36 and 95, weighted by activity. Later years are almost clean (0–1 of 35), because laying then stops at 18 C.
- v1.9.2 has the same path (`formica.html:1915ff`). v2 meets it more often because laying at 14–16 C now runs at activity ≥ 0.45 rather than near 0.
- Consequence: T-3h-07 (ALL) fails in any seasonal run where one such egg survives the winter uneaten (likely all of them; not run). Up to about a third of the first year's later eggs then miss the first spring, when a small colony most needs them.
- Fix: doc 13 step 6: "an egg below its `LTT` also accrues `chill`"; step 7: applies to eggs as well as halted larvae (`glass = 0`, `chill = 0`). Tested in `C-eggtrap-fix.py`: 0 of 38, 0 of 31, 0 of 43. It reads only the egg's own state and `T_season`, as larvae already do. Mark it FREE; no egg-diapause source was seen.
Effort: S.

### C7 | medium | phase 3 (3a) | CONFIRMED
**The 3a targets cannot tell a good founding from a bad one, and one is undefined.**
Where: `spec/targets.md:109`, `:391-455` (T-3a-01, -03, -04, -05); `12:109-111`; `13:111-112`; `OPEN-DECISIONS.md:691-704` (D19).
- T-3a-01 (28–70 d) is fixed by `LTT`/`SET`: 35.9 and 54.0 d if one larva is fed. T-3a-04 passes with one worker. In C2's table even eff 0.5 passes everything. Cohort size is REP.
- T-3a-03 wants zero "founding-cohort larvae halted", but the cohort is undefined. She refills to `Q_FOUND_BATCH` 22 throughout, and FOUND20 runs to about day 86, past the day-68 halt.
- Docs 12 and 13 say the cohort "has pupated by about day 54" at 20 C. That is the first *adult's* day. In the script (eff 1) 64% of the larvae that made workers pupated after day 54, the last on day 68, and 0–3 larvae per seed halted. At `Q_GLASS0` 95, doc 12's "under about 94", workers drop from 8–12 to 2–5.
- FOUND20/24 do not say whether 20/24 C is ambient or local. The chamber is 2.14 C warmer; ambient gives 43.7 / 32.0 d, local 55.9 / 36.8 d.
- Fix: declare FOUND20/24 as **local** temperature at the brood. Define the cohort as eggs laid before the first larva pupates. Make cohort size pass/fail with a **[declared]** floor (suggest median ≥ 8 at both temperatures until a sourced *L. niger* first-clutch count is found; the knowledge base has none). Correct both "day 54" sentences. Default `Q_GLASS0` 60 (halt on day 88, 0 halted in 8 seeds) or keep 80 and accept late larvae overwintering.
Effort: S.

### C8 | medium | phase 3 (3i), phase 5 | CONFIRMED (arithmetic)
**A shallow queen does not live to about day 5,881, and the OFF arm does not restore it.**
Where: `11:514-518` ("a queen founded at 25 mm and staying shallow should be close to it"); `spec/targets.md:103` (OFF); `02:259-264`.
- v2 ages her on **local** temperature. Mean annual activity at 25 mm is 0.660, so 3,400 / 0.660 = **5,150 d**, 12% short. Ambient: 0.576, 5,898 d, which matches v1.9.2's 5,881. By depth with the wave: 5,684 (50 mm), 6,124 (0.1 m), 6,310 (0.2 m), 6,632 (1 m).
- Without the wave the 25 mm figure is 5,145, so `soil_wave = off` changes nothing here. Doc 02 says `activity_input = ambient` **with** `soil_wave = off` reproduces v1.9.2; targets' OFF switches only the wave.
- Consequence: every REP comparison of rates in OFF (metabolism, ageing, laying, dig speed) carries an uncontrolled +15% activity at 25 mm and more in the arena.
- Fix: define OFF as `soil_wave = off` **and** `activity_input = ambient`, or add a third arm OFF-A for rate targets. Correct 11:514-518 to 5,150.
Effort: S.

### C9 | medium | phase 3 | CONFIRMED (arithmetic)
**Depth costs are understated, because below about 70 mm the static +2.14 C of the founding chamber becomes −0.8 C.**
Where: `11:519-523` and `12:330-334` (laying gap "up to the 26 to 31 day lag at 1 m", none at 25 mm); `02:452`, `12:318,337,384`, `13:130-135` ("1 m minimum about 10 C").
- Days from waking (day 222) to local ≥ 14 C, wave on / off: 0/0 at 25 mm; 10/10 at 50 mm; 19/17 at 0.1 m; 24/19 at 0.2 m; 30/19 at 0.5 m; **40/19** at 1 m.
- Larval degree-days per year: 2,692 at 25 mm, 1,972 at 0.1 m, 1,623 at 1 m. Young nests reach 140–190 mm, so ordinary depths matter, not only 1 m.
- The 1 m minimum is 9.4 C, not 10: the figures omit `NEST_OFFSET` 0.8.
- Fix: replace the prose figures with a table by depth generated from the thermal module.
Effort: S.

### C10 | medium | phase 3 (3g) | CONFIRMED (arithmetic); PLAUSIBLE (effect on T-3g-05)
**The thermal bias on carried brood cannot fire below about 60–80 mm.**
Where: `10:123-126` (step 7, margin 0.4 C); `spec/targets.md:1155-1165` (T-3g-05).
- The static gradient is (6/35)·e^(−z/35) C per mm. A 14 mm carry changes T by 0.4 C only above z = 63 mm; the longest carry (23 mm) above 80 mm; an egg's 3.5 mm above 14 mm. The wave's gradient is far smaller.
- Below that the rule never fires, so brood depth is set by where the queen and nurses are. T-3g-05 (pile tracks the warmest layer) then has a mechanism only in the top few cm. Doc 10 open question 8 still credits the band with holding brood ~4 C above ambient.
- Fix: report step 7's fire count by depth band. Make T-3g-05 REP below 60 mm. If depth tracking is wanted, compare with a remembered temperature across several carries, not one; decide with D-items on depth at 3g.
Effort: S.

### C11 | medium | phase 3 (3i) | CONFIRMED (arithmetic); PLAUSIBLE (cause of the mismatch)
**The Gompertz parameters are in the wrong time unit and do not reproduce the source's own means or its convergence.**
Where: `09:175-177`, `09:296`; `spec/parameters.toml:4080-4098` ("per metabolic day", class E); `spec/research/05-nanitics-and-lifespan.md:40-41`; `spec/targets.md:1401-1411` (T-3i-04).
- Kramer's fits are per **calendar** day at 22 C, where `activity` is 0.85. Applied per metabolic day they stretch life by 1/0.85: means become 655 and 365 d.
- Even per calendar day, ES gives a mean of **557 d**, not 434; IS gives 310, correct. An ES rate of 0.00497 or an intercept of 0.00072 would give 434, so a transcription or model-form difference is likely.
- The two hazards cross at ln(4.13)/0.0009 = **1,576 d**. At 400 d they still differ 2.9-fold. So T-3i-04's "converging by about 400 days" cannot come from these end points.
- Fix: re-read the paper's table before 3i. Store the parameters per calendar day at 22 C and divide the time argument by activity(22) = 0.85. Until then class `[unverified]` and T-3i-04's convergence clause REP.
Effort: S.

### C12 | medium | phase 1 (interface) | CONFIRMED
**The `Senses` contract omits the one input the dormancy rules need, and a function name differs.**
Where: `docs/FORMICA2-PLAN.md` §3.6 ("local temperature … Nothing else exists to be read"); `12:91-96`, `13:97-100` (read `T_season`); `02:160` exports `chill_rate`, `12:91` and `13:97` call `thermal.termination`.
- D20(a) makes `T_season` an input of the queen and of every larva. Phase 1 fixes `Senses` and the thermal module, and the plan has a lint against other reads.
- Fix: add to §3.6 "the season scalar `T_season`, exposed only to the dormancy clocks (D20)". Use one name, `chill_rate`, everywhere.
Effort: S.

### C13 | medium | phase 3 | CONFIRMED
**Step 3a's own targets need parts scheduled for 3d and 3h.**
Where: `docs/FORMICA2-PLAN.md` phase-3 table; `spec/targets.md:415-435`.
- T-3a-03 needs the larval clock (docs 12, 13: step 3h). Founding feeding needs larval hunger and begging (doc 06: 3d). T-3a-04's seasonal arm needs the queen's glass.
- Fix: move "glass, chill, halt, wake as item and queen state" and "larval hunger and begging" into 3a. Leave behaviour that needs workers in 3d and 3h.
Effort: S.

### C14 | low | phase 3 | CONFIRMED
**A founding queen can lay while dormant.**
Where: `12:89-90` ("Laying stops (document 11 step 16 requires active)"); `11:207-212` (step 11 has no such condition); `11:217` (late-egg eating only once established).
- In the seasonal arm the 14 C gate stops her about day 95, before the clock (day 115), so it is masked. At constant 20 C the fat floor usually stops her first. A queen who loses her first cohort, or a warm arm, reaches it.
- This also means the first-year onset is thermal, not clock. Doc 12's "first onset on day 115" is the flag only.
- Fix: step 11 "If **active** and `thermal.can_oviposit(T)` …".
Effort: S.

### C15 | low | phase 3 (3h) | CONFIRMED (arithmetic)
**Doc 14's winter figures and its winter geography are wrong.**
Where: `14:249-255`; `14:306-308`.
- It prices the 170-day spell at the minimum activity 0.25 (0.77 crop units). Onset is at 18 C ambient. The mean over the spell is 0.382 at 25 mm and 0.319 at 0.2 m: 1.17 and 0.98 units, i.e. 61–73% of `FAT_MAX`, not "under half". The queen at 4:1 pays about 1.6, not 1.0.
- "An ant leaving from depth meets her coldest soil near the surface **and in the arena**": the arena's minimum is 13.0 C, the warmest place in the world. At the thermal minimum the profile is 12.2 C at the surface, 9.2 at 25 mm, 6.9 at 100–150 mm, 10.0 at 1 m. The cold turn-back (`DORMANT_T` 10) can fire only between about 20 mm and 1 m, never outside. Doc 03:347-357 has this right.
- Fix: replace the figures; delete "and in the arena"; note the coldest layer is 0.1–0.2 m.
Effort: S.

---

## Checked and found sound
- Egg-to-adult at 20/24 C local: 54.0 and 35.9 d.
- The queen's stores outlast first emergence by about 80–95 d without workers.
- Chilling and waking on `T_season` are untouched by the wave. Even on local temperature all depths would wake within the same spring (day 222–241), so D20's risk is brood warmth, not the wave.
- The 150-day v1.x pause and v2's running glass give the same steady state from the second year at 365 days.

## Coverage
**Read in full:** BRIEF.md; subsystems 02, 03, 05, 06, 09, 10, 11, 12, 13, 14, 19; research notes 03, 04, 05; docs/HANDOFF.md; spec/README.md; spec/OPEN-DECISIONS.md.
**Read in part:** docs/FORMICA2-PLAN.md (lines 20–70, 296–525, 608–875, 1032–1153); spec/targets.md (1–455, 502–515, 724–810, 1174–1639); spec/parameters.toml (header; owners 02, 09–14); spec/lessons.md (queen, brood, dormancy rows); lasius_niger_knowledge_base.md (§§4–7, 9, 12, 13, 16); subsystem 01 (lines 95–330); experiments/reference-v192/REFERENCE.md (to line 140); harness.mjs; formica.html (368–450, 1682–1836, 1884–1990).
**Not read:** subsystems 04, 07, 08, 16, 17, 18; 15 (grep only); other research notes; the rest of formica.html; CHANGELOG.md (grep only). The Kramer, Kipyatkov and Lopatina papers were not consulted.
**Limits:** the founding script has no geometry. Whether 22 items fit against her body (`11` contact note) is not tested; if they do not, she lays past the batch rule.
