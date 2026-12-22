# 11 — The queen

## Purpose
The queen program: how one mated queen turns her own body into a first cohort
of workers, and afterwards turns what workers hand her into eggs, until she
starves or dies of age. Everything the colony is comes out of this program and
the worker program, so nothing in it may know more than she can touch.

## What v1.9.2 does
`QUEEN_PROGRAM(dtDay, dt)` is `formica.html:1688-1836`; her state is built at
`:968-979`. Distances are in v1.x px; on the v2 basis px x 0.5 = mm, and the
mm figure is given in brackets where it helps.

**Every tick, any phase**
- Age advances by `dtDay*thermNow` (`:1690`). At `age > Q_LIFE_DAYS` she dies on
  that tick, deterministically (`:1691-1693`). `thermNow` is a function of
  `ambient` only (document 02), so her age is a function of the temperature
  curve only.
- She steers at `broodCentroid()`, the mean position of every live brood item in
  the world, refreshed every 15 ticks (`:1696-1697`, `:1843-1849`, `:2038-2040`),
  and walks at 3.5 px per motion-second [1.75 mm], not thermally scaled
  (`:1698`).
- Phase 0 becomes phase 1 the tick `antCount>0`, wherever that worker is
  (`:1705`). It never goes back.
- She starts 16 px [8 mm] below the centre of the founding cavity (`:968`).
  The cavity is an ellipse of semi-axes 7 x 6 cells [17.5 x 15 mm] centred
  10 cells [25 mm] under the cap, joined to the entrance seam by an open shaft
  (`:576`, `:607-615`); document 01 owns it.

**Phase 0, founding (`:1713-1738`)**
- Histolysis: `muscle*Q_HISTOLYSIS*dtDay` moves from `muscle` to `crop`
  (`:1714-1715`). Basal: `fat -= Q_BASAL*dtDay` (`:1716`). Neither is thermally
  scaled, although worker metabolism is.
- Lays while `t >= DIAPAUSE_T`, `fat > 0.30` and `countBrood() < Q_FOUND_BATCH`
  (`:1720`). `countBrood()` is `colony.broodN` (`:1036`, set at `:1983`): the
  colony total, trophic eggs and pupae included.
- Rate `6*clamp((t-14)/10, 0, 1.4)` eggs per sim-day (`:1721`). Each egg costs
  `Q_EGG_FAT` fat and one sperm; 18% are trophic eggs, which also cost a sperm
  (`:1724-1728`). Eggs are scattered in a 14 x 10 px box [7 x 5 mm] around her
  (`:1727`).
- When `crop < 0.015` and `colony.larvae > 0` she calls `cannibaliseBrood()`
  (`:1734`, `:1891-1901`), which scans all brood with no distance test, takes a
  trophic egg, else an egg, else a larva, and adds `Q_CANNIB` (x2.2 for a larva)
  to her crop.
- Founding larvae are fed from the other side: each larva, anywhere, reads
  `queen.phase` and subtracts `Q_LARVA_CROP*dtDay` from `queen.crop`
  (`:1919-1922`). If the crop cannot pay, the larva destroys one whole trophic
  egg (anywhere) for that tick, or is marked starving (`:1923`, `:1985-1990`).
- She dies when `fat <= 0.001` **and** `crop <= 0.001` (`:1735`). Fat at zero
  alone changes nothing except that laying has already stopped.
- `queen.qp = 0.25` (`:1736`), and the function returns, so the sand-glass does
  not advance while founding.

**Phase 1, established (`:1746-1835`)**
- Intake is on the worker side: a state-0 worker within `Q_RETINUE_R` 26 px
  [13 mm] with `crop > HUNGRY` gives `min(crop - HUNGRY*0.5, room*TROPH_FRAC)`
  into `queen.fed` (`:1083-1087`). `queen.crop`, `queen.muscle` and histolysis
  are never touched again: what is left in them at the transition is stranded.
- `fed` loses `Q_FEED_DECAY` (15%) of itself per sim-day (`:1746`), to nowhere.
  This runs while dormant too; nothing reads `fed` for her survival.
- Dormancy (document 12) returns early at `:1753-1765`; while dormant she eats
  one viable egg within 90 px [45 mm] at 0.6 per sim-day for `fed += 0.02`
  (`:1763`, `:1884-1890`).
- `solicit` decays 1.4 per sim-day (`:1772`). `retinue` is counted over a 7 x 7
  block of 12 px occupancy cells (`OCC_CELL`, `:1507`; `:1851-1863`) and read
  only by the UI (`:2254`).
- Fat regains 0.004 per sim-day while `fed > 1`, without debiting `fed`
  (`:1774`).
- Below `DIAPAUSE_T` where she sits she stops laying (`:1776`).
- Laying rate (`:1781-1818`) is the product of: `nutrition = fed/Q_FEED_TARGET`;
  `supply` = larder meals within 70 px [35 mm], saturating at 4, and
  `solicit = 1` when it is under 0.4; `brake` = 1 minus (larvae with hunger
  over 1 plus 0.30 x viable eggs, both within 170 px [85 mm]) / 14;
  `thermal = clamp((t-14)/10, 0, 1.5)`; `senesce`, 1 until 70% of `Q_LIFE_DAYS`
  then linear to 0; and `signalCost`.
- Each egg costs `EGG_CROP` from `fed`; fertilised while `sperm > 0`, male
  afterwards (`:1823-1834`). Eggs are scattered in a 16 x 12 px box
  [8 x 6 mm] (`:1834`).

**An established queen has no energy cost at all** (verified this session
against the file text). `queen.fat` is written at four places: `:1716` (basal,
phase 0), `:1724` (egg, phase 0), `:1735` (read, phase 0 death test) and
`:1774`, the only phase-1 write, which is an increase when fed:
`if(queen.fat < 1) queen.fat = Math.min(1, queen.fat + 0.004*dtDay*(queen.fed>1?1:0));`.
Her ageing runs on metabolism (`:1690`); her reserves do not. So a queen whose
workers have all died cannot starve: she lives alone and sterile until
senescence. In the warm arm of the reference ensemble that is from around day
700 to day 3,990. It is not confined to the warm arm: in the seasonal lifetime
arm one seed of 12 lost its last worker on day 4,670 while the queen lived to
day 5,881, alone and sterile for 1,211 days. This sharpens the HANDOFF's "the queen regains fat for free"
leak (fault 13): the source claims a colony held warm "sits dormant at full
metabolic rate" (`:1748-1752`; also `:2046-2049`), but for the queen a warm
winter costs ageing and no energy, which is half of the warm-winter cost the
project claims.

**Reference ensemble (v1.9.2, HANDOFF section 6)**
- The queen dies on day 5,881 in every seasonal seed. Her lifespan is
  deterministic: metabolic age depends only on the temperature curve, which is
  the same for every seed. (Our arithmetic: 3400 / 5881 = 0.578 mean
  `thermNow`, so she lives 16.1 seasonal years against the "~15" and "~0.62x"
  of the comment at `:500-502`.)
- Warm arm, all 12 seeds at a constant 22 C: 13 to 15 workers in total, the
  last dies by day 230 to 1,430, and the queen then lives alone (above).

**Faults, all checked against the text**
1. Founding laying is gated on a colony total (`:1720`, `:1036`).
2. Cannibalism is gated on a colony total and acts at any distance (`:1734`,
   `:1891-1901`).
3. The phase change reads the colony population (`:1705`).
4. Founding larvae read `queen.phase` and drain `queen.crop` at any distance
   (`:1919-1923`).
5. She steers by a global average position (`:1696-1697`).
6. `signalCost = 1 - Q_QP_COST*Q_QP_INVEST` = 0.8125 is a constant fecundity
   tax (`:1816`). `queen.qp` is written at `:1692`, `:1736`, `:1754`, `:1776`,
   `:1820` and read only by the renderer and the UI (`:2206-2208`, `:2255`).
7. Her thermal factor is a curve of its own with two caps: 1.4 founding
   (`:1721`), 1.5 established (`:1812`).
8. Once established she cannot starve, and pays no upkeep: the only
   starvation test is in the founding branch (`:1735`), and no phase-1 line
   decreases `fat` (above). With no workers she lays nothing and lives to
   `Q_LIFE_DAYS`; the 498 days of post-extinction log in CHANGELOG v1.8c are
   this.
9. `solicit` does not decay while dormant, because that branch returns before
   `:1772`. A queen who was begging at onset begs all winter, and every
   attendant who rolls a feeding bout gains `QSOLICIT_GAIN` (`:1089`).
10. A founding starvation sets `phase=2` (`:1735`) and is then logged as
    `QUEEN DIED (senescence)` (`:2025-2026`). The same `else if` drops the
    event entirely when death and extinction share a tick (CHANGELOG v1.8c).
11. `queen.qp *= 0.999` and `*= 0.998` are per tick, not per unit time
    (`:1754`, `:1776`).
12. Cue radii of 70, 90 and 170 px [35, 45 and 85 mm] are not contact
    (`:1783`, `:1887`, `:1801`, `:1805`). At 85 mm the brake radius is about
    21 worker body lengths.
13. Stores do not balance. An egg costs 0.0125 fat and returns 0.030 crop when
    eaten (`:408`, `:411`); fat regain is free (`:1774`); `fed` decay goes
    nowhere (`:1746`).
14. Males vanish at eclosion with no counter (`:1975-1976`), so
    `laid = emerged + bDied + bEaten + alive` stops closing once sperm runs out.
15. By the text, the trophic-egg branch at `:1923` should almost never fire:
    it needs `crop < Q_LARVA_CROP*dtDay` (about 7e-6 per tick), and `:1734`
    refills the crop at 0.015 first whenever any brood exists. Fire rate not
    measured.

Recorded run for scale (`logs/thermal-year-v192/formica-year365-seed20260828-*`,
one seed, 10-day samples): 47 eggs laid by day 20, 32 eaten, 15 workers by day
40, glass first advancing at about day 36.

## The v2 rule
The queen has stores `fat` (`Q_FAT0` at the start), `muscle` (`Q_MUSCLE0`) and
`crop`; counters `sperm`, `age`, `lay`;
a begging level `solicit`; a flag `established`; and the clock of document 12.
`crop` is one store in both phases (v1.x used `crop` then `fed`). All three
stores are in one currency, the crop unit of document 05 (see *Stores and
budgets*). Everything she senses beyond her own state she senses by contact:
a body (worker, brood item, meal) is in contact with her when the gap between
its outline and her body outline is at most `CONTACT_GAP` (default 1 mm), the
one contact rule of every document (OPEN-DECISIONS X27). Her reach is her body
outline plus `CONTACT_GAP`; there is no separate queen radius (`Q_REACH` is
retired, X27).

**Body.** Her body for movement and clearance (document 16) is
`QUEEN_BODY_R` about 1.0 mm plus a FREE `QUEEN_GASTER_ALLOW` for the gaster,
which is unmeasured and swells with egg production. `QUEEN_HEAD_W` is
1.62 mm. Both rest on Seifert 1992 via research note 19: head width 1.62 mm,
mesosoma length 3.01 mm, mesosoma height about 1.80 mm `[E]`; mesosoma width
about 1.9 mm is an estimate from another species' ratio, not a measurement.
Decided 2026-12-13 (OPEN-DECISIONS D3).

**Temperature.** `T` in every step is local temperature where she stands
(document 02). The damped soil wave (`soil_wave`) is on by default in v2.0
(OPEN-DECISIONS X9), so `T` follows the annual wave damped and delayed by her
depth below the soil surface (there is no rock cap, OPEN-DECISIONS X28): at
the founding chamber (25 mm) nothing measurable; at 0.2 m about 0.91
of the surface amplitude, 5 days late; at 1 m 0.58 to 0.64, 26 to 31 days
late (document 02 step 12; research note 15). Her ageing, upkeep, laying gate
and walking speed all read it. Her dormancy clock does not (document 12).

**Physiology, every tick, own state only, in every phase (founding,
established active, established dormant)**
1. `age += dt * thermal.activity(T)`, in metabolic sim-days, `T` local.
2. Histolysis: `muscle * Q_HISTOLYSIS * dt` moves from muscle to crop, in every
   phase, until the muscle is gone. (v1.x stopped it at the transition.)
3. Upkeep: `Q_BASAL * thermal.activity(T) * dt` is respired from crop if crop
   can pay, else from fat; the same rule as a worker's burn (document 14,
   step 1). It runs while she is dormant. (v1.x: fat only, founding only,
   unscaled; nothing once established.)
4. If crop and fat are both empty she is starving and dies at the worker
   starvation hazard (document 14, step 5). Applies in every phase, so an
   established queen with no workers starves.
5. While `crop > Q_FAT_REGAIN_AT` and `fat < Q_FAT0`, crop moves to fat at
   `Q_FAT_REGAIN` per sim-day, one for one. (v1.x created this fat from
   nothing.)
6. `solicit` decays at `Q_SOLICIT_DECAY` per sim-day, in every phase.
7. Death at `age >= Q_LIFE_DAYS`. Cause is recorded as `senescence`; step 4
   records `starvation`. Whether `Q_LIFE_DAYS` is one number or drawn per
   queen is open (*Open questions* 7).

**Behaviour while not established (founding), one action per tick, first that applies**
8. *Accept food.* A worker in contact may transfer to her by the receiver rule
   of document 05. The first such transfer sets `established`.
9. *Feed a larva.* If a larva in contact is begging and
   `crop >= Q_MEAL_CROP`, transfer `Q_MEAL_CROP` to it; the larva is credited
   one `LARVA_MEAL`. If crop cannot pay and a trophic egg is in contact,
   give the larva that egg instead.
10. *Recycle.* If `crop < Q_CANNIB_AT` and a begging larva is in contact,
    eat one brood item in contact: a trophic egg, else an egg, else a
    larva. Crop gains the item's content times `Q_CANNIB_EFF`.
11. *Lay.* If `thermal.can_oviposit(T)`, `fat > Q_LAY_FAT_FLOOR` and fewer than
    `Q_FOUND_BATCH` brood items are in contact with her: accumulate
    `Q_FOUND_RATE * thermal.activity(T) * dt`; per whole egg pay `Q_EGG_FAT`,
    place it where she stands (document 19, step 9), and write her clock value
    into it (document 13). With probability `Q_TROPHIC_FRAC` it is a trophic
    egg, which uses no sperm.
12. Otherwise stay. She does not leave the founding cavity.

**Behaviour once established, one action per tick, first that applies**
13. *Accept food*, as step 8.
14. *Eat a late egg.* If dormant (document 12), at `Q_LATE_EGG_RATE` per
    sim-day, eat one viable egg in contact for `Q_LATE_EGG` crop.
15. *Beg.* If active, able to lay by temperature, and `supply < Q_SOLICIT_BELOW`,
    set `solicit = 1`. A worker in contact senses `solicit` (document 06 uses
    it). She never begs while dormant.
16. *Lay.* If active and `thermal.can_oviposit(T)`:
    `rate = Q_LAY_MAX * nutrition * supply * brake * thermal.activity(T) * senesce`.
    - `nutrition = clamp(crop / Q_FEED_TARGET, 0, 1)`.
    - `supply`: a leaky average, time constant `Q_SUPPLY_TAU`, of meals she
      senses in contact, saturating at `Q_SUPPLY_SAT`.
    - `brake = clamp(1 - (begging larvae + Q_BRAKE_EGG_W * viable eggs, in contact) / Q_BRAKE_N, 0, 1)`.
    - `senesce`: 1 until `Q_SENESCE_AT * Q_LIFE_DAYS`, then linear to 0.
    - Per whole egg pay `EGG_CROP`; skip if crop cannot pay. Worker-destined
      and `sperm -= 1` while `sperm > 0`; male afterwards. The egg is placed
      where she stands.
17. *Stay with company.* If she is in contact with brood or with workers she
    stays. If she is in contact with neither, she walks slowly at random, at
    `QUEEN_WALK_SPEED * thermal.activity(T)`, until she is (document 19,
    step 10). She climbs no gradient and knows no brood position. "In
    contact" is a gap of at most `CONTACT_GAP` between outlines (X27).

**The clock (OPEN-DECISIONS D7).** `DAY_SECONDS` is 3,000 motion-seconds per
sim-day (v1.x 14). Her physiology (steps 1 to 7) and her laying (steps 11 and
16) are on the development clock, per sim-day, and do not change with it.
What runs on the motion clock changes by a factor of 214 per sim-day, our
arithmetic, not a run:
- Step 17's walk: 1.75 mm per motion-second is 5,250 mm of path per sim-day
  at activity 1 (v1.x: 24.5 mm per sim-day at 14 motion-seconds). A queen out
  of contact searches over a far larger distance per sim-day than in v1.x,
  so the share of her life spent out of contact (document 19) is not
  comparable with v1.x.
- `Q_SOLICIT_DECAY` 1.4 per sim-day is 0.1 per motion-second at 14 and about
  0.00047 per motion-second at 3,000: one beg stays readable for about 2,100
  motion-seconds instead of about 10, and every attendant contact in that time
  can read it. It is a signal read on the motion clock, so its value is
  re-derived with document 06's gain, never copied.

**Differences from v1.9.2, and why**
- Steps 3 and 4 apply once established and while dormant. v1.9.2 charges an
  established queen nothing (above); v2 charges her upkeep from her own
  stores, which plan section 4 requires ("her stores obey the same budget as
  everyone's"). A queen whose workers have died now starves; in the warm arm
  this ends the v1.9.2 picture of a lone queen living to day 3,990 (warm) or
  1,211 days past her last worker (one seasonal seed).
- No `signalCost`. Research note 03 found no measured fecundity cost and none
  that is a constant tax. Nothing replaces it here.
- No steering. Step 17 replaces `broodCentroid()` with document 19's contact
  rule. The brood-odour climb in the earlier draft of step 17 is removed:
  `BROOD_ODOUR_R` is 0 by default and exists only as document 19's variant.
- One thermal factor from the one curve, no separate caps (fault 7).
- `Q_FEED_DECAY` is not carried: it removes crop with no named process. Basal
  respiration, eggs and fat regain are her only crop sinks. This makes a
  non-laying queen a much smaller sink than in v1.x: v1.x decay on a `fed` of
  1.6 is 0.24 per sim-day, against `Q_BASAL` 0.006 per sim-day in fat units
  (0.024 crop units on the conversion proposed in *Stores and budgets*). The
  reference ensemble has to say what it changes.
- All cue radii become contact (her outline plus `CONTACT_GAP`, X27), so `Q_SUPPLY_SAT` and `Q_BRAKE_N` cannot keep
  their v1.x values and are re-derived (*Open questions* 2).
- Founding larvae are fed by her action and hunger by their own rule
  (document 09), so founding feeding becomes temperature dependent.

**The queen signal (document 19 owns the rule)**
- Per research note 03 the signal (3-MeC31) is of very low volatility and is
  met by contact, on her cuticle and on her eggs. There is no queen gradient
  and no field: no worker can sense her beyond contact, and nothing homes on
  her. Attendants are workers held near her by the lower leaving probability
  `LEAVE_QUEEN_K` of document 19.
- She carries a signal strength that is a readout of her state (proposed:
  realised laying rate over `Q_LAY_MAX`, as v1.x `:1820`, which fits note 03's
  "honest indicator" of fecundity); the lay action stamps it on each egg; a
  worker in contact with her or an egg reads it. Whether any rule reads it in
  v2.0 is document 19's open question 2.
- It costs her nothing. Note 03: no source puts a number on a cost and none
  shows a constant tax on laying; the immune-challenge result fits a
  condition-dependent readout as well as a cost. `Q_QP_INVEST`, `Q_QP_COST` and
  `Q_QP_RANGE` are retired (document 19). Any future cost would need a measured
  basis and would be a debit from `crop` by a named process, never a
  multiplier on `rate`.
- She reads none of her own signal back except through step 16's brake, which
  note 03 item 5 (Holman et al. 2013) supports as weak self-inhibition by her
  own marked brood.
- Any decay of the signal is a scheduled pass in real time (fault 11).

## What should emerge
- **First workers on a literature timescale** at 20 and 24 C constant (plan
  step 3a), from a founding queen who loses about half her mass (`:1711`).
  Measured: day of first eclosion, cohort size, queen stores at that day,
  eggs laid against eggs eaten.
- **Laying tracks what the retinue delivers.** A foraging collapse lowers eggs
  per day with no rule connecting them (`:1742-1744`). Measured: windowed
  correlation of crop received and eggs laid; lag.
- **A retinue** exists as a statistic (workers in contact with her, windowed)
  that nothing in the model reads, and is larger than chance contact would give
  (document 19).
- **Every queen dies**, of a recorded cause, and an established queen with no
  workers starves instead of waiting for `Q_LIFE_DAYS`. Measured: cause of
  death per seed; days from the last worker's death to hers.
- **A warm winter costs her energy as well as age.** Measured: her fat and crop
  at reactivation, seasonal against warm arm (document 12), matched seeds.

## Evidence
- Fully claustral; metabolises fat body and histolysed flight muscle `[E]`
  (knowledge base s7).
- Queens eat some of their own eggs as recycling `[E]` (knowledge base s7).
- A claustral queen takes food if offered, and it raises nanitic output `[E]`
  (knowledge base s7, Biol. J. Linn. Soc. 2024; research note 05, source 5).
  Step 8 is consistent with it.
- In the field first eggs are often not laid until the next spring (Eidmann
  1926) `[E]`; in warm captivity within days to weeks (knowledge base s5).
- Monogynous, polyandrous `[E]`; pleometrosis in about 18% of foundations `[E]`
  (knowledge base s4, s7). Co-founding is not modelled.
- Protein drives queen fecundity `[E]` (knowledge base s9).
- Queen body length 8 to 11 mm, some sources 7 to 9 `[?]` (knowledge base s2); published measurements 6.6 to 10 mm, one paper 9.66 mm `[sec]` (research note 19). `QUEEN_BODY_LEN` 9 mm, swept 7 to 10 (OPEN-DECISIONS D56).
  Research note 19 retrieved no total length.
- Queen head width 1.62 mm (n 37), mesosoma length 3.01 mm (n 122), mesosoma
  height about 1.80 mm (from height over length 0.598) `[E]` (Seifert 1992,
  research note 19). Mesosoma width about 1.9 mm is an estimate from one
  *L. lasioides* ratio; the gaster is unmeasured (note 19).
- Queen lifespan commonly 10 to 15 years; record 28 to 29 years `[E]`
  (knowledge base s4, s16). The source comment at `:498-499` calls that record
  folklore. The two disagree; see *Open questions* 8.
- No measured size of a claustral founding cell was found. Research note 11
  gives chamber thickness 4.4 to 7.6 mm in young colonies of 106 to 503
  workers (García Ibarra 2024) `[E]`; that is the nearest sourced figure, and it
  is not a founding cell.
- Fat body over 40% of body mass; muscle fully replaced only about 10 months
  after dealation (Janet); thoracic crop formed with histolysis: source comment
  `:395-404`, Field Manual reference 12, no class recorded: `[unverified]`.
- Trophic eggs in the first clutch (`:1725-1726`): `[unverified]`.
- Senescence negligible until about 70% of lifespan (`:496-497`):
  `[unverified]`.
- Queens do not trade fecundity against longevity (*Temnothorax*; CHANGELOG
  v1.2), which is why there is no laying-cost term: no class recorded,
  `[unverified]`.
- Finite sperm from one flight, then male eggs only (`:1830-1831`):
  `[unverified]` as recorded.
- 3-MeC31 (research note 03): honest signal of fecundity `[E]`; very low
  volatility, met by contact `[E]`; weak self-inhibition of the queen `[E]`;
  no attraction or orientation assay for *L. niger* found; cost contested and
  never measured as a fecundity cost `[?]`.
- No energy cost of an established queen is in the v1.x source at all, so no
  v1.x value of `Q_BASAL` was ever tested outside founding.

## Parameters
| Name | v1.x value | v2 value | Unit | Class |
|---|---|---|---|---|
| `Q_FAT0` | 1.0 | 1.0 queen-fat units until the currency is set (*Stores and budgets*) | store units | FREE |
| `Q_MUSCLE0` | 0.55 | same | store units | FREE |
| `Q_HISTOLYSIS` | 0.045 | same | fraction of muscle per sim-day | FREE |
| `Q_BASAL` | 0.006, founding only, unscaled | same, at `thermal.activity = 1`, every phase | fat per sim-day | FREE |
| `Q_EGG_FAT` | 0.0125 | same | fat per egg | FREE |
| `Q_LARVA_CROP` | 0.0062 | replaced by `Q_MEAL_CROP` | crop per larva per sim-day | FREE |
| `Q_MEAL_CROP` *(new)* | none | 0.0207 = `Q_LARVA_CROP * LARVA_MEAL / LARVA_HUNGER` | crop per larval meal | FREE |
| `Q_FOUND_BATCH` | 22, colony-wide | 22, in contact with her | brood items | FREE |
| `Q_CANNIB` | 0.030 per egg | replaced by `Q_CANNIB_EFF` | crop | FREE |
| `Q_CANNIB_EFF` *(new)* | 2.4 implied (0.030 / 0.0125) | at most 1 | fraction of content recovered | FREE |
| `LITERAL_cannibal_larva_multiplier` | 2.2 (`:1900`) | subsumed by content | | FREE |
| `LITERAL_founding_cannibal_trigger` (`Q_CANNIB_AT`) | 0.015 (`:1734`) | same | crop | FREE |
| `LITERAL_founding_lay_fat_floor` (`Q_LAY_FAT_FLOOR`) | 0.30 (`:1720`) | same | fat | FREE |
| `LITERAL_founding_lay_rate` (`Q_FOUND_RATE`) | 6 (`:1721`) | same | eggs per sim-day | FREE |
| `LITERAL_trophic_egg_fraction` (`Q_TROPHIC_FRAC`) | 0.18 (`:1727`) | same | probability | FREE |
| `LITERAL_founding_death_floor` | 0.001 (`:1735`) | removed; step 4 | | FREE |
| `LITERAL_egg_scatter` | 14 x 10 and 16 x 12 px boxes (`:1727`, `:1834`) | removed; egg placed where she stands | mm (7 x 5 and 8 x 6 mm on the new basis) | FREE |
| `LITERAL_queen_start_offset` | 16 px below cavity centre (`:968`) | removed: she starts on the chamber floor (document 01) | mm | FREE |
| `Q_LAY_MAX` | 24 | same | eggs per sim-day | FREE |
| `Q_FEED_TARGET` | 1.6 | same | crop | FREE |
| `Q_CROP` | 2.5 | same | crop capacity | FREE |
| `Q_FEED_DECAY` | 0.15 | removed | per sim-day | FREE |
| `EGG_CROP` | 0.05 | same | crop per egg | FREE |
| `Q_RETINUE_R` | 26 px [13 mm] | removed; contact (`CONTACT_GAP`, document 19) | mm | FREE |
| `Q_REACH` | none (cue radii 70 to 170 px) | retired: her outline plus `CONTACT_GAP` (OPEN-DECISIONS X27) | | |
| `DIAPAUSE_T` | 14 | same, inside `thermal.can_oviposit` | C | FREE |
| `LITERAL_queen_laying_thermal_curve` | /10, caps 1.4 and 1.5 | removed; `thermal.activity` | | FREE |
| `LITERAL_queen_fat_regain` (`Q_FAT_REGAIN`, `Q_FAT_REGAIN_AT`) | 0.004, above `fed` 1 (`:1774`), not debited | same, debited from crop | per sim-day; crop | FREE |
| `LITERAL_solicit_decay` (`Q_SOLICIT_DECAY`) | 1.4 (`:1772`), 0.1 per motion-second at 14 | re-derived on the 3,000 s clock with document 06's gain (1.4 per sim-day would be 0.00047 per motion-second); every phase | per sim-day | FREE |
| `LITERAL_queen_solicit_below` (`Q_SOLICIT_BELOW`) | 0.4 (`:1788`) | same | supply | FREE |
| `LITERAL_queen_larder_cue_radius` | 70 px [35 mm] (`:1783`) | contact (X27) | mm | FREE |
| `LITERAL_queen_supply_saturation` (`Q_SUPPLY_SAT`) | 4 (`:1787`) | to be re-derived | meals | FREE |
| `Q_SUPPLY_TAU` *(new)* | none | to be swept | sim-days | FREE |
| `LITERAL_queen_brake_radius` | 170 px [85 mm] (`:1801`, `:1805`) | contact (X27) | mm | FREE |
| `LITERAL_queen_brake` (`Q_BRAKE_EGG_W`, `Q_BRAKE_N`) | 0.30, 14 (`:1811`) | 0.30; N re-derived | weight; count | FREE |
| `LITERAL_late_egg_eating` (`Q_LATE_EGG_RATE`, `Q_LATE_EGG`) | 0.6, 90 px [45 mm], 0.02 (`:1763`, `:1887-1888`) | 0.6; contact (X27); 0.02 | per sim-day; mm; crop | FREE |
| `Q_QP_INVEST`, `Q_QP_COST` | 0.75, 0.25 | retired (document 19) | | FREE |
| `Q_QP_RANGE` | 30, renderer only | retired (document 19) | | FREE |
| `LITERAL_qp_constants` | 0.25, 0.999, 0.998 per tick | document 19 | | FREE |
| `Q_LIFE_DAYS` | 3400 | same; one number or drawn, *Open questions* 7 | metabolic sim-days | ? |
| `Q_SENESCE_AT` | 0.70 | same | fraction of `Q_LIFE_DAYS` | unverified |
| `Q_SPERM` | 14000 | same | fertilised eggs | FREE |
| `LITERAL_queen_speed` (`QUEEN_WALK_SPEED`, document 19) | 3.5 px per motion-second (`:1698`), unscaled; 24.5 mm per sim-day | 1.75, times `thermal.activity`; 5,250 mm per sim-day at activity 1 on the 3,000 s clock | mm per motion-second | FREE |
| `QUEEN_HEAD_W` *(new)* | none | 1.62 | mm | E (Seifert 1992, note 19) |
| `QUEEN_BODY_R` *(new)* | none | about 1.0 (mesosoma height 1.80 mm measured, width about 1.9 mm estimated) | mm | E for the mesosoma, estimate for the width |
| `QUEEN_GASTER_ALLOW` *(new)* | none | 0.25 (document 01 step 6; X31), swept 0 to 0.25 at the 3 mm shaft; unmeasured | mm added to `QUEEN_BODY_R` for the gaster | FREE |
| `QUEEN_BODY_LEN` *(new)* | none | 9, swept 7 to 10 (published 6.6 to 10 mm; OPEN-DECISIONS D56) | mm | sec, swept |
| `CONTACT_GAP` (document 16) | 26 px [13 mm] retinue, other cue radii larger | 1, swept 0 to 2; gap between body outlines (OPEN-DECISIONS X27) | mm | FREE |
| `LITERAL_queen_steering` | 1.2, 1.2, 1.4 (`:1697`, `:1841`) | removed; she does not steer (step 17) | | FREE |
| `LITERAL_phase_change_population` | 0 (`:1705`) | removed; step 8 | | FREE |

Her reach is her body outline plus `CONTACT_GAP` (OPEN-DECISIONS X27), so a
worker or item touching her gaster tip is in contact however long she is
(8 to 11 mm `[?]`). The v1.x cue radii it replaces (35 to 85 mm) are 4 to 10
of her body lengths: they are not contact at any basis. A consequence to
check: `Q_FOUND_BATCH` (step 11) now counts only items touching her, so a
22-item founding pile (v1.x scatters it over a 7 x 5 mm box) counts in full
only if it lies against her body; founding outcome (target 3a) shows whether
the batch rule still stops her.

## Senses used
| Sense | Radius | Note |
|---|---|---|
| Brood items, meals, by kind and stage | contact: gap to her outline ≤ `CONTACT_GAP` (X27) | Item outlines by stage from document 10 |
| Larval begging | contact (X27) | As a nurse senses it (document 06) |
| Workers in contact; workers offering food | gap between outlines ≤ `CONTACT_GAP` (document 16; OPEN-DECISIONS X27) | |
| Local temperature | where she stands | Follows the damped soil wave at her depth (`soil_wave` on by default, OPEN-DECISIONS X9; document 02) |
| Own state | | Including the leaky `supply` memory |

She senses no brood odour and no other queen-related field (document 19). She
must tell a trophic egg from a viable one by touch (steps 10, 14). v1.x
assumes this; `[unverified]`.

## Stores and budgets
| Quantity | Created | Moved | Destroyed |
|---|---|---|---|
| `fat`, `muscle` | at founding only | muscle to crop; crop to fat | respiration (step 3, every phase); into eggs |
| `crop` | never | from workers; to larvae; to fat | respiration; into eggs |
| Eggs | by laying, paid in fat or crop | | eaten (part returns to crop); hatch |
| `sperm` | at founding only | | one per fertilised egg |

**One currency.** Steps 3 and 5 move matter between `crop` and `fat`, so the
two must be in one unit. Document 05's sugar budget is in crop units,
including fat. v1.x keeps the queen's fat in its own unit (`Q_FAT0` = 1). One
conversion is implied by v1.x and proposed here, `[FREE]`: an egg costs
0.0125 fat while founding and 0.05 crop once established (`Q_EGG_FAT`,
`EGG_CROP`), so if an egg is the same object in both phases, 1 queen-fat unit
= 4 crop units. On that conversion `Q_FAT0` is 4 crop units (2.5 times a
worker's `FAT_MAX` of 1.6) and `Q_BASAL` is 0.024 crop units per sim-day at
activity 1, 1.33 times a worker's `METAB` of 0.018. Whether that is the
conversion is open (*Open questions* 1). Muscle and its protein content need
the protein budget of documents 05 and 09 before `Q_CANNIB_EFF` and
`Q_MEAL_CROP` mean anything (fault 13).

Male eclosion is a counted exit from the brood budget (fault 14). The queen's
body at death leaves the sugar budget as a counted term, as a worker's does
(document 14).

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| Founding | first transfer from a worker; or death | about 5 weeks at 24 C and 8 at 20 C to first workers (`:372`); up to a year if she overwinters first `[E]` |
| Established, active | document 12 onset; or death | `GLASS_LEN` |
| Established, dormant | document 12 reactivation; or death (starvation included) | see document 12 |
| Established with no workers | starvation (step 4) | crop plus fat over upkeep. From the parameters, fat alone: `Q_FAT0 / Q_BASAL` = 167 sim-days at activity 1, 196 at 22 C (activity 0.85), 667 at 0.25. Flag beyond that. v1.9.2: unbounded until senescence |
| Dead | none; the body is an item (middens are phase 10) | |

## Lessons
- `model_reads_no_colony_total` (faults 1 to 3)
- `larva_does_not_read_the_queen_at_a_distance` (fault 4)
- `no_global_brood_centroid` (fault 5)
- `no_scripted_fecundity_tax` (fault 6)
- `one_temperature_curve_for_every_rate` and `one_thermal_curve` (fault 7)
- `queen_is_not_an_unbounded_sink` (faults 8 and 13; steps 3 to 5)
- `queen_does_not_bury_the_nest_in_eggs` (step 16's egg term)
- `every_death_is_logged_with_its_cause` (fault 10)
- `run_ends_when_the_colony_is_extinct` (CHANGELOG v1.8c padding)
- `no_tradeoff_term_the_literature_contradicts` (the discarded strain
  accumulator, v1.2)
- `brood_budget_closes` (males, fault 14)
- `trophic_eggs_develop_or_die` (trophic eggs in steps 9 to 11)
- `every_rule_fires` (fault 15; trophic-egg feeding)

Not in `lessons.md`: `established_queen_can_starve` (fault 8 and the
phase-1 energy finding), `per_tick_decay_is_stated_per_unit_time` (fault 11),
`queen_lifespan_variance_is_declared` (*Open questions* 7).

## 3D notes
- Contact is a gap between outlines in three dimensions, so a pile on the
  wall or ceiling against her body counts. In the slab it reduces to the
  outline's footprint plus `CONTACT_GAP`.
- With no global brood position, a queen separated from the pile has only
  step 17's random walk to find company again. Document 19 names the measure:
  the share of her life spent out of contact. Whether nurses moving brood
  (document 10) leave her behind is unknown until run.
- The founding cavity's size and whether its shaft is open or plugged are
  document 01's. v1.x's cavity, converted, is 35 x 30 mm in section, about 4 to
  7 times the 4.4 to 7.6 mm chamber thickness research note 11 measured in
  young colonies; no claustral cell size was found. This rule needs only that
  the cavity holds her and a founding pile in contact with her.
- Her ageing and upkeep read local temperature (steps 1, 3), so where she sits
  in a volume changes both. The damped soil wave is on by default in v2.0
  (OPEN-DECISIONS X9; research note 15; document 02), so a deep queen ages and
  respires on a flatter, later year than a shallow one: at 1 m her soil swings
  about 10 to 22 C against 7 to 25 C at the surface (document 02 step 12). At
  the winter minimum both sit at or below `THERM_ZERO` (10 C), so both are on
  the `THERM_LO` floor; the difference is in summer (deep is cooler, she ages
  slower) and in the autumn and spring shoulders (deep lags by up to a month).
  Lifespan in calendar days therefore depends on her depth history and gets a
  seed-dependent spread even if `Q_LIFE_DAYS` is one number. This does not
  decide *Open questions* 7; it changes what the default arm measures.
- `Q_LIFE_DAYS` 3400 was set against v1.x ageing on `ambient` (3400 / 5881 =
  0.578 mean `thermNow`). The v1.9.2 figure "dies on day 5,881 in every
  seasonal seed" is a target only against a `soil_wave = off` arm; with the
  wave on, a queen founded at 25 mm and staying shallow should be close to it
  (nothing measurable at that depth), and one that moves deep will not.
- Her laying gate (`thermal.can_oviposit(T)`, `DIAPAUSE_T` 14 C) reads her
  soil, so with the wave a deep queen woken in spring by `T_season`
  (document 12) may wait for her soil to pass 14 C before she lays, up to the
  26 to 31 day lag at 1 m; in autumn her thermal stop comes later than a
  shallow queen's. Consequence for document 12's onset attribution.
- Body clearance: her cross-section is about 1.6 to 1.9 mm (head width,
  mesosoma height, estimated mesosoma width) plus the gaster allowance.
  Document 01's founding shaft is one 3 mm tube, the entrance included
  (swept 2.5 to 5 mm; OPEN-DECISIONS D55); it passes her with a gaster
  allowance up to 0.5 mm, 0.25 mm at the 2.5 mm end. Her length is
  `QUEEN_BODY_LEN` 9 mm, swept 7 to 10 (D56).
  Whether she ever needs to pass it is document 01's and 16's.

## Control
Rule variant *global queen*: steps 9 to 11 and 16 read colony totals as v1.9.2
does (batch on total brood, recycle on any larva anywhere, cue radii 35 and
85 mm). If founding outcome and the laying response to a foraging collapse do
not differ from the local rule, the local senses carry no information and the
claim "she lays to what she can touch" is empty.

Rule variant *free queen*: steps 3 and 4 apply only while founding, as v1.9.2.
Run against the default in both the seasonal and the warm arm, it attributes
how much of any warm-winter cost comes from her upkeep rather than her ageing.

## Open questions
1. **Currencies.** What fat, muscle and crop are in the sugar and protein
   budgets, and the conversion efficiencies. The 1 queen-fat = 4 crop units
   proposed under *Stores and budgets* is implied by v1.x, not sourced.
   Decided with documents 05, 09 and 14; until then `Q_CANNIB_EFF` is the only
   safe statement (at most 1).
2. **`Q_SUPPLY_SAT`, `Q_BRAKE_N`, `Q_SUPPLY_TAU` at contact range.** v1.x values are
   tied to 35 and 85 mm (70 and 170 px). Decided by logging, in the frozen
   v1.9.2 through a harness `transform`, how many meals, stalled larvae and eggs
   lie within about `CONTACT_GAP` of her body outline when the v1.x factors take their usual
   values; then swept.
3. **Is the multiplicative `supply` gate right at all.** With a small radius it
   may sit at zero and stop laying outright. The alternative is to drop the cue
   and let protein reach her by trophallaxis, so the limit is mechanical; the
   source records that letting her eat from the larder starved the brood
   (`:1826-1827`). Decided by document 05's choice on what a crop carries, and
   by the fire counter on step 16.
4. **Does she revert** to feeding larvae herself if every worker dies. Not in
   this rule. Needs evidence.
5. **An `eat item` action.** The plan's action list has none; steps 10 and 14
   need it, as do larvae and nurses elsewhere.
6. **Thermal scaling of histolysis.** Step 2 leaves it unscaled as v1.x; Janet's
   10 months has no stated temperature.
7. **Deterministic lifespan.** Now confirmed by the reference ensemble: the
   queen dies on day 5,881 in every seasonal seed, because her metabolic age
   depends only on the temperature curve. Every lifetime run therefore ends its
   reproductive life on the same day, and an ensemble has no variance in it.
   Workers draw theirs (`:1004`, uniform 0.7 to 1.3). Options: keep one number
   and say so; draw per queen with a declared `[FREE]` spread; or a hazard as
   research note 05 recommends for workers (no queen hazard was found).
8. **The 29-year record**: `[E]` in the knowledge base, folklore in the source
   comment. One of them should be corrected; it does not change a parameter.
9. **Does a trophic egg use sperm, and can she tell one by touch.** Research.
10. **The established queen's energy budget.** v1.9.2 charges her nothing once
    established (*What v1.9.2 does*). Steps 3 and 4 charge `Q_BASAL` times
    activity from crop, then fat, in every phase including dormancy. Open:
    which store pays first, whether `Q_BASAL` (set for founding, unscaled,
    never tested on an established queen) is the right size, and whether the
    warm-arm queen, now able to starve, still outlives her workers. The
    workerless state is not only a warm-arm artefact: one seasonal seed of 12
    had a queen alone from day 4,670 to 5,881. Decided by the *free queen*
    control and the reference ensemble.
11. **`Q_REACH`.** Decided 2026-12-13 via X27 (OPEN-DECISIONS D27): `Q_REACH`
    is retired; her reach is her body outline plus `CONTACT_GAP`, the one
    contact rule for workers, the queen, brood and food items.
