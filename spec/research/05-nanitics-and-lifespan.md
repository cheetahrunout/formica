# 05 — Nanitics, larval nutrition, body size and lifespan

Researched 2026-12-13. **[full]** = full text read this session, **[abs]** =
abstract or repository record, **[sec]** = known only through another paper or
a search summary.

## Question

Are the first workers smaller, and why? Does larval nutrition set adult size
and lifespan in *L. niger* or close relatives? Are there measured lifespans of
early vs later cohorts? v1.9.2 sets lifespan from colony population —
`EARLY_LIFE:430, LATE_LIFE:310`, commented "measured cohort life expectancies"
(`formica.html:369`, `:1977–1979`) — does that have a source?

## What is established

- **The 430 / 310 figures have a source, and it is for *L. niger*.** Kramer,
  Schaible & Scheuerlein (2016): mean lifespan 434.35 ± 43.58 days (95% CI),
  maximum 1129 days, for workers born in early-stage colonies; 309.23 ± 36.24
  days, maximum 1094 days, for workers born in intermediate-stage colonies.
  Cox regression: n = 310, 260 events, p < 0.001. [E] (1)
- What "early" and "later" meant in that study — this matters for the model:
  - Early stage (ES): callows taken in June–July of the year *after* founding,
    from colonies ~8 months old holding 18 ± 8 workers. These are **not** the
    founding queen's own first nanitic brood; they are the next summer's
    workers of a still-tiny colony.
  - Intermediate stage (IS): callows from the same 17 source colonies a year
    later, at ~20 months, 250 ± 79 workers (range 122–392).
  - Both were kept in queenless artificial cohorts of similar size (36 ± 7 and
    58 ± 18), with brood to tend, **at constant 22 °C with no hibernation**,
    fed weekly, in the laboratory. All were dead by May 2014. [E] (1)
- The lifespan difference was fixed before eclosion: cohorts lived in the same
  social environment, cohort size as a time-varying covariate was not a
  significant predictor, and the authors conclude that "differences in
  mortality risk must have been established during larval development in the
  source colony." [E] (1)
- The difference is early-life mortality, not a shifted maximum: ES workers had
  lower hazard until about 400 days of age, after which the two groups were
  indistinguishable; the first 50% of deaths came earlier in IS, the last 50%
  did not differ. Gompertz fits: ES h(t) = 0.000416·exp(0.003287 t), IS h(t) =
  0.001719·exp(0.002387 t). [E] (1)
- Body size: ES head width 1.08 ± 0.07 mm (n = 57), IS 1.15 ± 0.06 mm (n = 50),
  p < 0.001, with heavy overlap — the IS distribution still contains a clear
  share of small workers. So the longer-lived cohort was the **smaller** one.
  [E] (1)
- The authors explicitly doubt that size causes the lifespan difference: "We
  doubt that the observed differences in lifespan are driven by differences in
  body size. Rather, we suspect that physiological mechanisms are the basis."
  They cannot disentangle size from "quality". [E] (1)
- Why first workers are small: a claustral queen rears them entirely from body
  reserves, "apparently trading off worker size against worker number"
  (attributed to Tschinkel 1988), and minims/nanitics are more efficient at
  brood rearing than later, larger workers (attributed to Porter & Tschinkel
  1986, fire ants). [E] as stated in (1); primary evidence is *Solenopsis
  invicta* (2)
- In *S. invicta*, the first workers are the smallest of the colony's life and
  worker size rises as the colony grows. [E] other species (2)
- In *L. niger*, colony *size* rather than age drives the shift from individual
  foraging to mass recruitment; Kramer et al. cite a threshold of ~75 workers
  for the switch to cooperative foraging and "regular sized" workers. [E] (3,
  threshold as cited in 1)
- **Larval nutrition does set adult size in *L. niger*.** In an 8-month colony
  feeding experiment, diet protein:carbohydrate ratio and feeding frequency
  each significantly affected head width of young workers in *L. niger* (with
  an interaction); more protein and more frequent feeding gave larger workers.
  In *L. neoniger* feeding frequency, but not diet ratio, was significant.
  Colony growth was lowest on the most carbohydrate-biased diet (1:16) and
  with feeding only every other week. [E] (4)
- Feeding founding queens increases the number of pupae and nanitic workers
  (already in the knowledge base). [E] (5, [sec])
- Field *L. niger* workers differ in size by task (title-level: foragers vs
  intranidal workers). [E] (6 — result direction not extracted)
- Across 18 ant species, body size predicted worker longevity, and small
  colonies invest in large long-lived workers — the *opposite* direction to the
  within-species *L. niger* result. [E] comparative (7, [sec])

## What is not known or contested

- **No measured lifespan of true founding-brood nanitics was found** for *L.
  niger*. The 434-day figure is for second-summer workers of 18-worker
  colonies. v1.x's comment "Nanitics are small, not short-lived" is a
  reasonable extrapolation, not a measurement.
- The knowledge base's "nanitics ~3–6 months; later workers up to 12–14 months"
  [C] runs opposite to Kramer et al. and has no source I could find.
- "Nanitics are ⅓ to ½ the size of later workers" (knowledge base, marked [E]
  there): no source found this session. The only measured contrast I found is
  1.08 vs 1.15 mm head width (6%) between 18-worker and 250-worker colonies.
  Treat the ⅓–½ figure as [unverified].
- **No experiment was found linking larval feeding to adult *lifespan*** in
  *L. niger* or any *Lasius*. Size → lifespan is positive across species (7),
  negative across colony stages within *L. niger* (1), and of either sign in
  other ants (Kramer et al. note positive in *S. invicta*, reversed in
  *Oecophylla* and *Acromyrmex*). Contested.
- The lab values (22 °C, no winter, no foraging risk, queenless) are intrinsic
  survival; field lifespans will be shorter and include extrinsic mortality.
- Kramer et al. cite Kutter & Stumper (1969) for an average worker lifespan of
  "one to two years"; not seen.

## Implications for the model

1. **What v1.x did is a faithful copy of the numbers and an unfaithful copy of
   the mechanism.** The study says the fate was "established during larval
   development in the source colony"; v1.x read colony population at eclosion.
   The repair the plan proposes — body size and lifespan follow from how the
   larva was fed — matches the paper's conclusion about *when* the difference
   is set, and (4) supplies the evidence that feeding sets size.
2. **Local rule:** each larva accumulates what it is actually fed (amount,
   protein share, number of feeds). At pupation, adult size is a function of
   that total — supported for *L. niger* (4). A founding queen's larvae are fed
   little, from her reserves, so they come out small with no special case.
3. **Lifespan from the same larval record is the invented step.** The direction
   needed to reproduce Kramer et al. is "less-provisioned larva → smaller adult
   → lower early-life hazard", which the authors themselves decline to
   attribute to size. So: declare the mapping from larval provisioning to adult
   hazard [FREE], state that its sign is chosen to match (1), and sweep it
   including zero and the opposite sign.
4. **Use hazard, not a fixed lifespan.** The paper gives two Gompertz curves
   that converge by ~400 days. Implementing a per-ant baseline hazard that
   depends on her larval record, converging at old age, reproduces the measured
   shape; a fixed 430/310-day death age does not.
5. **Separate intrinsic from extrinsic mortality.** 434/309 days are intrinsic,
   at 22 °C without winter. Foraging risk should emerge from mechanics (the
   project's one rule), and the thermal dependence of ageing goes through the
   single `thermal` scalar — its form over winter is [FREE], since the cohorts
   never experienced one.
6. **Target, not input:** head width ~1.08 mm in an ~18-worker colony and
   ~1.15 mm at ~250 workers; mean lifespan ~434 vs ~309 days under lab
   conditions. These belong in `targets.md` as things the larval-feeding rule
   should reproduce without being told the colony size.

## Sources

1. Kramer BH, Schaible R, Scheuerlein A (2016). Worker lifespan is an adaptive
   trait during colony establishment in the long-lived ant *Lasius niger*.
   *Exp Gerontol* 85:18–23.
   https://www.rug.nl/research/gelifes/tres/publications/_pdf/Kramer_etal_ExpGerontol_2016.pdf [full]
2. Tschinkel WR (1988). Colony growth and the ontogeny of worker polymorphism
   in the fire ant, *Solenopsis invicta*.
   https://www.bio.fsu.edu/~tschink/publications/1988-1.pdf [abs via search
   record; **other species**]. Porter & Tschinkel (1986), "Adaptive value of
   nanitic workers in newly founded red imported fire ant colonies", *Ann
   Entomol Soc Am* 79:723–726, is known only as cited in (1). [sec]
3. Mailleux AC, Deneubourg JL, Detrain C (2003). How does colony growth
   influence communication in ants? *Insectes Sociaux* 50:24–31.
   https://link.springer.com/doi/10.1007/s000400300004 [abs via search record;
   the 75-worker threshold is as cited in (1), not confirmed in the abstract]
4. Gutiérrez Y, Phung T, Mumma H, et al. (2020). Growth and survival of the
   superorganism: ant colony macronutrient intake and investment. *Ecol Evol*.
   https://pmc.ncbi.nlm.nih.gov/articles/PMC7391535/ [full, first ~80% of the
   page; head-width values are in a figure and were not extracted]
5. *Biol J Linn Soc* (2024) feeding experiment on claustral *L. niger* queens,
   as already listed in `lasius_niger_knowledge_base.md`; repository copy
   surfaced at https://dea.lib.unideb.hu/bitstreams/1669b66a-3988-4993-9d2f-6309717c9a50/download [sec]
6. Okrutniak M, Rom B, Turza F, Grześ IM (2020). Body size differences between
   foraging and intranidal workers of the monomorphic ant *Lasius niger*.
   *Insects* 11(7):433. https://pmc.ncbi.nlm.nih.gov/articles/PMC7411844 [full, methods only]
7. "Body size predicts ant worker longevity: a hierarchical analysis…" (2025;
   authors not captured), with a Dryad dataset on 18 species reporting worker
   lifespans of 23–394 days.
   https://experts.illinois.edu/en/publications/body-size-predicts-ant-worker-longevity-a-hierarchical-analysis-o/ ;
   https://datadryad.org/dataset/doi:10.5061/dryad.j0zpc86s4 [sec]
