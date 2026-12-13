# 11 — The queen

## Purpose
The queen program: how one mated queen turns her own body into a first cohort
of workers, and afterwards turns what workers hand her into eggs, until she
starves or dies of age. Everything the colony is comes out of this program and
the worker program, so nothing in it may know more than she can touch.

## What v1.9.2 does
`QUEEN_PROGRAM(dtDay, dt)` is `formica.html:1688-1836`; her state is built at
`:968-979`. Distances below are px / 5.

**Every tick, any phase**
- Age advances by `dtDay*thermNow` (`:1690`). At `age > Q_LIFE_DAYS` she dies on
  that tick, deterministically (`:1691-1693`).
- She steers at `broodCentroid()`, the mean position of every live brood item in
  the world, refreshed every 15 ticks (`:1696-1697`, `:1843-1849`, `:2038-2040`),
  and walks at 0.7 cm per motion-second, not thermally scaled (`:1698`).
- Phase 0 becomes phase 1 the tick `antCount>0`, wherever that worker is
  (`:1705`). It never goes back.

**Phase 0, founding (`:1713-1738`)**
- Histolysis: `muscle*Q_HISTOLYSIS*dtDay` moves from `muscle` to `crop`
  (`:1714-1715`). Basal: `fat -= Q_BASAL*dtDay` (`:1716`). Neither is thermally
  scaled, although worker metabolism is.
- Lays while `t >= DIAPAUSE_T`, `fat > 0.30` and `countBrood() < Q_FOUND_BATCH`
  (`:1720`). `countBrood()` is `colony.broodN` (`:1036`, set at `:1983`): the
  colony total, trophic eggs and pupae included.
- Rate `6*clamp((t-14)/10, 0, 1.4)` eggs per sim-day (`:1721`). Each egg costs
  `Q_EGG_FAT` fat and one sperm; 18% are trophic eggs, which also cost a sperm
  (`:1724-1728`).
- When `crop < 0.015` and `colony.larvae > 0` she calls `cannibaliseBrood()`
  (`:1734`, `:1850`), which scans all brood with no distance test, takes a
  trophic egg, else an egg, else a larva, and adds `Q_CANNIB` (x2.2 for a larva)
  to her crop (`:1891-1901`).
- Founding larvae are fed from the other side: each larva, anywhere, reads
  `queen.phase` and subtracts `Q_LARVA_CROP*dtDay` from `queen.crop`
  (`:1919-1922`). If the crop cannot pay, the larva destroys one whole trophic
  egg (anywhere) for that tick, or is marked starving (`:1923`, `:1985-1990`).
- She dies when `fat <= 0.001` **and** `crop <= 0.001` (`:1735`). Fat at zero
  alone changes nothing except that laying has already stopped.
- `queen.qp = 0.25` (`:1736`), and the function returns, so the sand-glass does
  not advance while founding.

**Phase 1, established (`:1746-1835`)**
- Intake is on the worker side: a state-0 worker within 5.2 cm
  (`Q_RETINUE_R`) with `crop > HUNGRY` gives `min(crop - 0.2, room*TROPH_FRAC)`
  into `queen.fed` (`:1083-1087`). `queen.crop`, `queen.muscle` and histolysis
  are never touched again: what is left in them at the transition is stranded.
- `fed` loses `Q_FEED_DECAY` (15%) of itself per sim-day (`:1746`), to nowhere.
- Dormancy (document 12) returns early at `:1753-1765`; while dormant she eats
  one viable egg within 18 cm at 0.6 per sim-day for `fed += 0.02`
  (`:1763`, `:1884-1890`).
- `solicit` decays 1.4 per sim-day (`:1772`). `retinue` is counted over a 7 x 7
  block of 2.4 cm occupancy cells (`:1851-1863`) and read only by the UI
  (`:2254`).
- Fat regains 0.004 per sim-day while `fed > 1`, without debiting `fed`
  (`:1774`).
- Below `DIAPAUSE_T` where she sits she stops laying (`:1776`).
- Laying rate (`:1781-1818`) is the product of: `nutrition = fed/Q_FEED_TARGET`;
  `supply` = larder meals within 14 cm, saturating at 4, and `solicit = 1` when
  it is under 0.4; `brake` = 1 minus (larvae with hunger over 1 plus 0.30 x
  viable eggs, both within 34 cm) / 14; `thermal = clamp((t-14)/10, 0, 1.5)`;
  `senesce`, 1 until 70% of `Q_LIFE_DAYS` then linear to 0; and `signalCost`.
- Each egg costs `EGG_CROP` from `fed`; fertilised while `sperm > 0`, male
  afterwards (`:1823-1834`).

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
8. Once established she cannot starve: the only starvation test is in the
   founding branch (`:1735`). With no workers she lays nothing and lives to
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
12. Cue radii of 14, 18 and 34 cm are not contact (`:1783`, `:1887`, `:1801`,
    `:1805`).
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
The queen has stores `fat`, `muscle`, `crop`; counters `sperm`, `age`, `lay`;
a begging level `solicit`; a flag `established`; and the clock of document 12.
`crop` is one store in both phases (v1.x used `crop` then `fed`). `REACH` is
her contact reach as declared in *Senses used*.

**Physiology, every tick, own state only**
1. `age += dt * thermal.activity(T)`, in metabolic sim-days.
2. Histolysis: `muscle * Q_HISTOLYSIS * dt` moves from muscle to crop, in every
   phase, until the muscle is gone. (v1.x stopped it at the transition.)
3. Basal cost `Q_BASAL * thermal.activity(T) * dt` is respired from crop if
   crop can pay, else from fat. (v1.x: fat only, founding only, unscaled.)
4. If crop and fat are both empty she is starving and dies at the worker
   starvation hazard (document 14, step 5). Applies in every phase.
5. While `crop > Q_FAT_REGAIN_AT` and `fat < Q_FAT0`, crop moves to fat at
   `Q_FAT_REGAIN` per sim-day. (v1.x created this fat from nothing.)
6. `solicit` decays at `Q_SOLICIT_DECAY` per sim-day, in every phase.
7. Death at `age >= Q_LIFE_DAYS`. Cause is recorded as `senescence`; step 4
   records `starvation`.

**Behaviour while not established (founding), one action per tick, first that applies**
8. *Accept food.* A worker in contact may transfer to her by the receiver rule
   of document 05. The first such transfer sets `established`.
9. *Feed a larva.* If a larva within `REACH` is begging and
   `crop >= Q_MEAL_CROP`, transfer `Q_MEAL_CROP` to it; the larva is credited
   one `LARVA_MEAL`. If crop cannot pay and a trophic egg is within `REACH`,
   give the larva that egg instead.
10. *Recycle.* If `crop < Q_CANNIB_AT` and a begging larva is within `REACH`,
    eat one brood item within `REACH`: a trophic egg, else an egg, else a
    larva. Crop gains the item's content times `Q_CANNIB_EFF`.
11. *Lay.* If `thermal.can_oviposit(T)`, `fat > Q_LAY_FAT_FLOOR` and fewer than
    `Q_FOUND_BATCH` brood items lie within `REACH`: accumulate
    `Q_FOUND_RATE * thermal.activity(T) * dt`; per whole egg pay `Q_EGG_FAT`,
    place it within `REACH`, write her clock value into it (document 13). With
    probability `Q_TROPHIC_FRAC` it is a trophic egg, which uses no sperm.
12. Otherwise stay. She does not leave the chamber.

**Behaviour once established, one action per tick, first that applies**
13. *Accept food*, as step 8.
14. *Eat a late egg.* If dormant (document 12), at `Q_LATE_EGG_RATE` per
    sim-day, eat one viable egg within `REACH` for `Q_LATE_EGG` crop.
15. *Beg.* If active, able to lay by temperature, and `supply < Q_SOLICIT_BELOW`,
    set `solicit = 1`. A worker in contact senses `solicit` (document 06 uses
    it). She never begs while dormant.
16. *Lay.* If active and `thermal.can_oviposit(T)`:
    `rate = Q_LAY_MAX * nutrition * supply * brake * thermal.activity(T) * senesce`.
    - `nutrition = clamp(crop / Q_FEED_TARGET, 0, 1)`.
    - `supply`: a leaky average, time constant `Q_SUPPLY_TAU`, of meals she
      senses within `REACH`, saturating at `Q_SUPPLY_SAT`.
    - `brake = clamp(1 - (begging larvae + Q_BRAKE_EGG_W * viable eggs, within REACH) / Q_BRAKE_N, 0, 1)`.
    - `senesce`: 1 until `Q_SENESCE_AT * Q_LIFE_DAYS`, then linear to 0.
    - Per whole egg pay `EGG_CROP`; skip if crop cannot pay. Worker-destined
      and `sperm -= 1` while `sperm > 0`; male afterwards.
17. *Stay with brood.* If no brood item is within `REACH`, walk up the brood
    odour of document 19 if her antennae sense any; otherwise stay.

**Differences from v1.9.2, and why**
- No `signalCost`. Research note 03 found no measured fecundity cost and none
  that is a constant tax. Nothing replaces it here.
- One thermal factor from the one curve, no separate caps (fault 7).
- `Q_FEED_DECAY` is not carried: it removes crop with no named process. Basal
  respiration, eggs and fat regain are her only crop sinks. This makes a
  non-laying queen a much smaller sink than in v1.x and needs the reference
  ensemble to say what it changes.
- All cue radii become `REACH`, so `Q_SUPPLY_SAT` and `Q_BRAKE_N` cannot keep
  their v1.x values and are re-derived (*Open questions* 2).
- Founding larvae are fed by her action and hunger by their own rule
  (document 09), so founding feeding becomes temperature dependent.

**What this program needs from document 19 (queen signal)**
- Per research note 03 the signal is a contact mark of very low volatility, on
  her cuticle and on her eggs. The queen program needs: a signal strength she
  carries that is a readout of her state (proposed: realised laying rate over
  `Q_LAY_MAX`; v1.x `:1820`); the lay action stamps it on each egg; a worker in
  contact with her reads it. She reads none of it back except through step 16's
  brake, which research note 03 item 5 supports as weak self-inhibition by her
  own marked brood.
- Workers must end up in contact with her without knowing where she is.
  Document 19 owns how (arrestment on contact, brood aggregation).
- If document 19 adopts a production cost, it must be a debit from `crop` per
  unit signal, declared `[FREE]`; never a multiplier on `rate`.
- All decay of the signal is a scheduled pass in real time (fault 11).

## What should emerge
- **First workers on a literature timescale** at 20 and 24 C constant (plan
  step 3a), from a founding queen who loses about half her mass (`:1711`).
  Measured: day of first eclosion, cohort size, queen stores at that day,
  eggs laid against eggs eaten.
- **Laying tracks what the retinue delivers.** A foraging collapse lowers eggs
  per day with no rule connecting them (`:1742-1744`). Measured: windowed
  correlation of crop received and eggs laid; lag.
- **A retinue** exists as a statistic (workers in contact with her, windowed)
  that nothing in the model reads.
- **Every queen dies**, of a recorded cause, and an established queen with no
  workers starves instead of waiting for `Q_LIFE_DAYS`.

## Evidence
- Fully claustral; metabolises fat body and histolysed flight muscle `[E]`
  (knowledge base s7).
- Queens eat some of their own eggs as recycling `[E]` (knowledge base s7).
- A claustral queen takes food if offered, and it raises nanitic output `[E]`
  (knowledge base s7, Biol. J. Linn. Soc. 2024). Step 8 is consistent with it.
- In the field first eggs are often not laid until the next spring (Eidmann
  1926) `[E]`; in warm captivity within days to weeks (knowledge base s5).
- Monogynous, polyandrous `[E]`; pleometrosis in about 18% of foundations `[E]`
  (knowledge base s4, s7). Co-founding is not modelled.
- Protein drives queen fecundity `[E]` (knowledge base s9).
- Queen lifespan commonly 10 to 15 years; record 28 to 29 years `[E]`
  (knowledge base s4, s16). The source comment at `:498-499` calls that record
  folklore. The two disagree; see *Open questions* 8.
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
- 3-MeC31: honest signal of fecundity `[E]`; very low volatility `[E]`; weak
  self-inhibition of the queen `[E]`; cost contested and unmeasured `[?]`
  (research note 03).

## Parameters
| Name | v1.x value | v2 value | Unit | Class |
|---|---|---|---|---|
| `Q_FAT0` | 1.0 | same | store units | FREE |
| `Q_MUSCLE0` | 0.55 | same | store units | FREE |
| `Q_HISTOLYSIS` | 0.045 | same | fraction of muscle per sim-day | FREE |
| `Q_BASAL` | 0.006 | same, at `thermal.activity = 1` | per sim-day | FREE |
| `Q_EGG_FAT` | 0.0125 | same | fat per egg | FREE |
| `Q_LARVA_CROP` | 0.0062 | replaced by `Q_MEAL_CROP` | crop per larva per sim-day | FREE |
| `Q_MEAL_CROP` *(new)* | none | 0.0207 = `Q_LARVA_CROP * LARVA_MEAL / LARVA_HUNGER` | crop per larval meal | FREE |
| `Q_FOUND_BATCH` | 22, colony-wide | 22, within `REACH` | brood items | FREE |
| `Q_CANNIB` | 0.030 per egg | replaced by `Q_CANNIB_EFF` | crop | FREE |
| `Q_CANNIB_EFF` *(new)* | 2.4 implied (0.030 / 0.0125) | at most 1 | fraction of content recovered | FREE |
| `LITERAL_cannibal_larva_multiplier` | 2.2 (`:1900`) | subsumed by content | | FREE |
| `LITERAL_founding_cannibal_trigger` (`Q_CANNIB_AT`) | 0.015 (`:1734`) | same | crop | FREE |
| `LITERAL_founding_lay_fat_floor` (`Q_LAY_FAT_FLOOR`) | 0.30 (`:1720`) | same | fat | FREE |
| `LITERAL_founding_lay_rate` (`Q_FOUND_RATE`) | 6 (`:1721`) | same | eggs per sim-day | FREE |
| `LITERAL_trophic_egg_fraction` (`Q_TROPHIC_FRAC`) | 0.18 (`:1727`) | same | probability | FREE |
| `LITERAL_founding_death_floor` | 0.001 (`:1735`) | removed; step 4 | | FREE |
| `LITERAL_egg_scatter` | 1.4 x 1.0 and 1.6 x 1.2 (`:1727`, `:1834`) | within `REACH` | cm half-widths | FREE |
| `Q_LAY_MAX` | 24 | same | eggs per sim-day | FREE |
| `Q_FEED_TARGET` | 1.6 | same | crop | FREE |
| `Q_CROP` | 2.5 | same | crop capacity | FREE |
| `Q_FEED_DECAY` | 0.15 | removed | per sim-day | FREE |
| `EGG_CROP` | 0.05 | same | crop per egg | FREE |
| `Q_RETINUE_R` | 5.2 | removed; contact | cm | FREE |
| `DIAPAUSE_T` | 14 | same, inside `thermal.can_oviposit` | C | FREE |
| `LITERAL_queen_laying_thermal_curve` | /10, caps 1.4 and 1.5 | removed; `thermal.activity` | | FREE |
| `LITERAL_queen_fat_regain` (`Q_FAT_REGAIN`, `Q_FAT_REGAIN_AT`) | 0.004, above 1 (`:1774`) | same, debited | per sim-day; crop | FREE |
| `LITERAL_solicit_decay` (`Q_SOLICIT_DECAY`) | 1.4 (`:1772`) | same | per sim-day | FREE |
| `LITERAL_queen_solicit_below` (`Q_SOLICIT_BELOW`) | 0.4 (`:1788`) | same | supply | FREE |
| `LITERAL_queen_larder_cue_radius` | 14 (`:1783`) | `REACH` | cm | FREE |
| `LITERAL_queen_supply_saturation` (`Q_SUPPLY_SAT`) | 4 (`:1787`) | to be re-derived | meals | FREE |
| `Q_SUPPLY_TAU` *(new)* | none | to be swept | sim-days | FREE |
| `LITERAL_queen_brake_radius` | 34 (`:1801`, `:1805`) | `REACH` | cm | FREE |
| `LITERAL_queen_brake` (`Q_BRAKE_EGG_W`, `Q_BRAKE_N`) | 0.30, 14 (`:1811`) | 0.30; N re-derived | weight; count | FREE |
| `LITERAL_late_egg_eating` (`Q_LATE_EGG_RATE`, `Q_LATE_EGG`) | 0.6, 18 cm, 0.02 (`:1763`, `:1887-1888`) | 0.6; `REACH`; 0.02 | per sim-day; cm; crop | FREE |
| `Q_QP_INVEST`, `Q_QP_COST` | 0.75, 0.25 | removed | | FREE |
| `Q_QP_RANGE` | 30, renderer only | removed | cm | FREE |
| `LITERAL_qp_constants` | 0.25, 0.999, 0.998 per tick | document 19 | | FREE |
| `Q_LIFE_DAYS` | 3400 | same | metabolic sim-days | ? |
| `Q_SENESCE_AT` | 0.70 | same | fraction of `Q_LIFE_DAYS` | unverified |
| `Q_SPERM` | 14000 | same | fertilised eggs | FREE |
| `LITERAL_queen_speed` | 0.7 (`:1698`) | same, thermally scaled | cm per motion-second | FREE |
| `LITERAL_queen_steering` | 1.2, 1.2, 1.4 (`:1697`, `:1841`) | document 16 | | FREE |
| `LITERAL_phase_change_population` | 0 (`:1705`) | removed; step 8 | | FREE |

## Senses used
| Sense | Radius | Note |
|---|---|---|
| Brood items, meals, by kind and stage | `REACH`, proposed 2 cm | Her body is about 1 cm `[?]` (knowledge base s2). 2 cm must hold a 22-item founding pile, which v1.x scatters over 2.8 x 2.0 cm. `[FREE]` |
| Larval begging | `REACH` | As a nurse senses it (document 06) |
| Workers offering food | contact | |
| Local temperature | where she stands | |
| Brood odour | antennal | Step 17 only; document 19 |
| Own state | | Including the leaky `supply` memory |

She must tell a trophic egg from a viable one by touch (steps 10, 14). v1.x
assumes this; `[unverified]`.

## Stores and budgets
| Quantity | Created | Moved | Destroyed |
|---|---|---|---|
| `fat`, `muscle` | at founding only | muscle to crop; crop to fat | respiration; into eggs |
| `crop` | never | from workers; to larvae; to fat | respiration; into eggs |
| Eggs | by laying, paid in fat or crop | | eaten (part returns to crop); hatch |
| `sperm` | at founding only | | one per fertilised egg |

Fat, muscle and crop need one currency each in the sugar and protein budgets
before `Q_EGG_FAT`, `Q_CANNIB_EFF` and `Q_MEAL_CROP` mean anything (fault 13).
Male eclosion is a counted exit from the brood budget (fault 14).

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| Founding | first transfer from a worker; or death | about 5 weeks at 24 C and 8 at 20 C to first workers (`:372`); up to a year if she overwinters first `[E]` |
| Established, active | document 12 onset; or death | `GLASS_LEN` |
| Established, dormant | document 12 reactivation; or death | see document 12 |
| Established with no workers | starvation (step 4) | crop plus fat over basal cost; flag beyond that |
| Dead | none; the body is an item (middens are phase 10) | |

## Lessons
- `queen_reads_no_colony_total` (faults 1 to 5)
- `established_queen_can_starve` (fault 8)
- `queen_death_cause_is_logged` and `death_and_extinction_same_tick` (fault 10)
- `run_ends_at_extinction` (CHANGELOG v1.8c padding)
- `per_tick_decay_is_dt_scaled` (fault 11)
- `no_scripted_penalty` (fault 6)
- `no_tradeoff_without_evidence` (the discarded strain accumulator, v1.2)
- `brood_budget_closes` (v1.8; males, fault 14)
- `mechanism_fires` (fault 15; trophic-egg feeding)
- `single_thermal_curve` (fault 7)

(Names to be reconciled with `lessons.md`.)

## 3D notes
- "Within `REACH`" is a sphere along surfaces, so a pile on the wall or ceiling
  beside her counts. In the slab it reduces to a disc.
- With no global brood position, a queen separated from the pile has only step
  17 to get back. Whether nurses moving brood (document 10) leave her behind is
  unknown until run.
- v1.x cuts the founding chamber with an open shaft (`:607-615`); whether a v2
  founding chamber is sealed is document 01's.

## Control
Rule variant *global queen*: steps 9 to 11 and 16 read colony totals as v1.9.2
does (batch on total brood, recycle on any larva anywhere, cue radii 14 and
34 cm). If founding outcome and the laying response to a foraging collapse do
not differ from the local rule, the local senses carry no information and the
claim "she lays to what she can touch" is empty.

## Open questions
1. **Currencies.** What fat, muscle and crop are in the sugar and protein
   budgets, and the conversion efficiencies. Decided with documents 05 and 09;
   until then `Q_CANNIB_EFF` is the only safe statement (at most 1).
2. **`Q_SUPPLY_SAT`, `Q_BRAKE_N`, `Q_SUPPLY_TAU` at `REACH`.** v1.x values are
   tied to 14 and 34 cm. Decided by logging, in the frozen v1.9.2 through a
   harness `transform`, how many meals, stalled larvae and eggs lie within 2 cm
   of her when the v1.x factors take their usual values; then swept.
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
7. **Deterministic lifespan.** Every queen dies at exactly 3400 metabolic days,
   so an ensemble has no variance in it. Workers draw theirs (`:1004`). Needs a
   decision and, if drawn, a distribution with a source.
8. **The 29-year record**: `[E]` in the knowledge base, folklore in the source
   comment. One of them should be corrected; it does not change a parameter.
9. **Does a trophic egg use sperm, and can she tell one by touch.** Research.
