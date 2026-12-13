# 13 — Nest volume regulation

Researched 2026-12-13. Access level is stated per source: **[full]** = full text
read this session, **[abs]** = abstract or repository record read, **[sec]** =
known only through what another paper or a search summary says about it.
"Our arithmetic" marks a number computed here from figures a source gives.

## Question

How does nest volume track worker number? What produces the saturating
dynamics, and what stops digging? Do nests shrink or get backfilled when a
colony declines? What happens to excavated soil inside the nest?

## What is established

### Volume against worker number

- ***Lasius niger*: final nest volume and digging rate both grow almost in
  proportion to the number of ants**; adding even a few workers to a finished
  nest makes it grow again, following the same pattern as the first
  excavation; the authors describe digging as self-limiting ("digging acts as
  a negative feedback that controls nest enlargement"). [E] (1, abstract as
  returned by search; the full text is paywalled and was not read)
- ***L. niger* in a 2 mm layer:** final dug area 75.2 ± 42.8 cm² for 300
  workers and 20.2 ± 8.0 cm² for 50, i.e. 0.251 ± 0.143 and 0.404 ± 0.160 cm²
  per ant. Area per ant falls with group size: the relation is sublinear here.
  With a 0.2 cm layer this is about 0.05 and 0.08 cm³ per ant (our
  arithmetic). [E] (2)
- Same setup, 50 workers, two substrates: plateau 16.6 ± 7.5 cm² (sand) and
  15.5 ± 6.1 cm² (sand with 25% clay); about 0.06 to 0.07 cm³ per ant (our
  arithmetic). The stopping area (15.5 and 14.6 cm²) "does not depend on nest
  shape or material". [E] (3)
- ***L. niger* in 3D soil columns:** about 14 to 28 cm³ of void for 253 to 503
  workers after 100 days, about 0.04 to 0.06 cm³ per worker (our arithmetic).
  Colony growth and nest volume rose together: the warmer treatments had both
  more workers and larger nests. [E] (4)
- ***L. flavus* in 3D:** 100 workers, fitted asymptote 3,500 mm³ in 48 h,
  about 0.035 cm³ per worker (our arithmetic); some nests hit the container
  floor. [E] (5)
- ***Messor sancta*:** total excavated volume almost proportional to worker
  number; a model built from individual rules reproduced the linear relation.
  Other genus. [E] (6, abstract as returned by search)
- ***Pogonomyrmex badius* in the field:** total chamber area scales as worker
  number to the power 0.87, so floor area per ant falls as colonies grow;
  volume behaves almost identically. Other genus. [E] (7)
- ***Odontomachus brunneus*:** about 2 cm² of chamber floor per worker at every
  colony size. Three *Aphaenogaster* species: nest size grows more slowly than
  the population. Other genera. [E] (8, search summary)
- ***Camponotus fellah*:** for fixed groups nest volume grows logistically to a
  saturation that scales linearly with population; younger workers dig more;
  after an induced collapse all ages dig until the lost volume is restored.
  Other genus. [E] (9, abstract and editors' summary; full text would not load)

### Dynamics, and what stops digging

- *L. niger*: sigmoid growth with cooperation exponent α = 1.72 ± 0.33 (300
  ants) and 1.38 ± 0.33 (50 ants); half the final area at 8.8 ± 3.8 h and
  12.2 ± 5.4 h; activity then "almost totally ceases". [E] (2)
- *L. niger* in soil: fastest digging at the start, intense from day 1 to 28,
  low from day 28 to 88; one treatment resumed digging after day 50, which the
  authors attribute to renewed brood production. [E] (4)
- *L. flavus* in 3D: a saturating exponential (not logistic) fits, with the
  maximum rate between 3 and 6 h. [E] (5)
- *M. sancta*: the model predicts logistic dynamics and a near stop "despite
  the absence of any explicit negative feedback". Other genus. [E] (6, sec)
- Fire ants: three stages, constant rate, rapid decay, then decay as t^(-1/2).
  A cellular-automaton model in which each ant only estimates its own collision
  frequency reproduced all three; a scaling argument with no interactions at
  all gives the long-time power law, because the face recedes from the
  entrance. Other genus. [E] (10)
- *Atta colombica*: excavation rate correlates with mean walking speed; as the
  tunnel grows the chance of an ant meeting the digging face falls. Other
  genus. [E] (11, as summarised in (10) and search results)
- **Common to all of these: nothing counts ants or measures the nest.** The
  proposed stop is always that digging dilutes the local stimulus (density at
  the face, or encounters), which is the negative feedback in (1).

### Shrinking and backfilling

- ***L. niger* refills galleries.** CT showed voids of intermediate density,
  interpreted as refilled chambers, mostly in the first few centimetres below
  the surface (peak at 3.7 to 7.0 cm depth on day 88). They were small, about
  2% of nest volume, and significantly larger under a heated surface on day
  28. The authors read this as ants abandoning hot shallow chambers and
  refilling "the less crowded upper chambers" while leaving the populous lower
  nest untouched. [E] (4)
- *L. niger* in formicaria: material was relocated "in both vertical
  directions". [E] (12)
- *L. flavus*, 48 h: no infilling of existing tunnels observed. [E] (5)
- ***P. badius*, layered coloured sand: about 2.5% of 13 kg of excavated sand
  was deposited below ground** (321 g of sand found in a layer it did not come
  from). About 75% of that lay in the top 30 cm. By weight it was 42% backfill
  of chambers, 40% chamber floors, 1% filled shafts, 16% unclassified. In the
  uppermost chamber about 20% of the floor area was backfilled. This is the
  project's churn benchmark, confirmed against the paper; note that it counts
  only sand that crossed a colour boundary, so it is a minimum. Other genus.
  [E] (13)
- ***Trachymyrmex septentrionalis*, same method: about 17% of excavated sand
  stayed below ground**, from thin floor linings to complete backfilling of
  chambers, and shafts were often backfilled; 11 times more sand moved up than
  down; chamber volume implied by surface sand averaged 505 cm³ against 286 cm³
  measured, so about 44% of excavated volume was no longer open. Other genus.
  [E] (14)
- *Pogonomyrmex occidentalis* in the laboratory deposited "about half" of
  excavated soil below the surface; the reviewer doubts this represents field
  colonies. Other genus. [?] (15, as reported in (16))
- *Acromyrmex lundii* is reported to adjust chamber and tunnel size to the
  number of workers and the presence of brood and fungus, by digging or by
  refilling with pellets previously removed. Other genus. [E] (17, as reported
  in (4); the abstract seen does not mention refilling)
- *Formica* mounds in a 31-year prairie record grew and then declined in
  volume, and worker number correlated with mound volume. Other genus, epigeal
  mound. [?] (18, search summary)

### Soil inside the nest

- Pellets are dropped and picked up repeatedly on the way out (*P. badius*,
  mean 4.4 colours per pellet at the surface) and may be incorporated into
  chamber floors and walls. [E] (13)
- In leaf-cutting ants few workers carry a pellet all the way; pellets
  accumulate inside and are relayed. [E] (19)

## What is not known or contested

- **No experiment was found in which workers were removed, or a colony
  declined, and the nest was then seen to shrink.** Every volume-regulation
  experiment adds ants or lets them grow. Backfilling is documented; backfilling
  *in response to population loss* is not. The v1.3 mechanism (fill where
  long-term occupancy is low) is consistent with (4) and (14) but is not
  demonstrated by them.
- Proportional or sublinear? (1) says almost proportional; (2), from the same
  laboratory and species, finds less area per ant in larger groups; field
  *Pogonomyrmex* is sublinear (0.87). [?]
- The 2D per-ant figures depend on the 2 mm layer: ants cannot choose the third
  dimension, so area per ant times layer thickness is only an estimate of
  volume per ant. That the result (0.05 to 0.08 cm³) lands on the 3D figure
  (0.04 to 0.06 cm³) is encouraging and may be partly coincidence.
- The 3D figure (4) is for young colonies with brood at 100 days; the nests
  were still being enlarged in one treatment. It is not an equilibrium.
- What the saturation volume per ant is in a mature colony of thousands:
  unsourced for *Lasius*.
- The benchmark for churn is a range, not a number: 2.5% (13), 17% (14), about
  half (15). The three are different species, colony histories and durations.
  The 2.5% is from a colony planted without brood in October and dug up in
  May.
- Whether refilled soil is distinguishable from undisturbed soil to an ant:
  unsourced.

## Implications for the model

- A local rule consistent with the evidence needs **no volume term at all**.
  Dig probability depends on crowding the ant senses at the face (note 12);
  each dig lowers that crowding; the stop is emergent. The test that the rule
  is right is the *L. niger* add-workers experiment (1): add workers to a
  settled nest and it must grow again along the same curve.
- Backfill: a laden worker inside the nest may drop her pellet where local
  use is low. The evidence supports three things: fill is common near the
  surface (4)(13); fill is done with pellets in transit or brought back in
  (13)(17); fill spares the populous part (4). It does not support a
  particular trigger. Reading "long-term occupancy" from a per-voxel field is
  local in space; whether an ant can sense it is an assumption and should be
  stated as one (a decaying nestmate-odour mark on the walls would be the
  mechanistic reading, and *L. niger* home-range marking with cuticular
  hydrocarbons is already in the project).
- The churn the model produces should be compared with a range of 2.5 to 17%
  and reported with its definition. The *P. badius* number counts material
  that ended in a different depth layer, not every refilled cell.
- v1.x "cells per ant" should be replaced by volume per worker in cm³ and
  compared with 0.04 to 0.08. At 1 cm voxels this is 12 to 25 workers per
  voxel of void, which a whole-voxel dig cannot represent for small colonies
  (see note 11).

### Candidate validation targets

| Quantity | Target | Source |
|---|---|---|
| Void volume per worker at saturation, 50 to 500 workers | 0.035 to 0.08 cm³ | *L. niger* (2)(3)(4), *L. flavus* (5); our arithmetic |
| Scaling exponent of volume on workers | between 0.87 and 1 | (1)(2)(7) |
| Dynamics for a fixed group | Sigmoid, half of final volume in about 9 to 12 h for 50 to 300 workers at 20 °C, then near-stop | *L. niger* (2) |
| Add-workers test | Nest resumes growth and resettles at the new size | *L. niger* (1) |
| Share of excavated soil left below ground | 2.5% (lower bound, *P. badius*) to 17% (*T. septentrionalis*) | (13)(14) |
| Where fill occurs | Mostly in the uppermost part of the nest; populous deep part untouched | *L. niger* (4), *P. badius* (13) |
| Refilled volume, young colony | about 2% of nest volume | *L. niger* (4) |
| Control | With the crowding term removed, volume must not track worker number | follows from (1) |

Free parameters that would be invention: the occupancy averaging time, the
fill threshold and its hysteresis, `CELL_COMMIT` or any equivalent. None has a
measured counterpart. The nest-size ratchet in the open items has no field
datum to be compared against either way.

## Sources

1. Rasse P., Deneubourg J.-L. (2001). Dynamics of nest excavation and nest size
   regulation of *Lasius niger* (Hymenoptera: Formicidae). *Journal of Insect
   Behavior* 14(4): 433–449. **[sec: abstract sentences as returned by search;
   publisher page requires login]** https://doi.org/10.1023/A:1011163804217
2. Toffin E., Di Paolo D., Campo A., Detrain C., Deneubourg J.-L. (2009). Shape
   transition during nest digging in ants. *PNAS* 106: 18616–18620. **[full]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC2773997
3. Toffin E., Kindekens J., Deneubourg J.-L. (2010). Excavated substrate
   modulates growth instability during nest building in ants. *Proc. R. Soc. B*
   277: 2617–2625. **[full]** https://pmc.ncbi.nlm.nih.gov/articles/PMC2982035
4. García Ibarra F., Jouquet P., Bottinelli N., Bultelle A., Monnin T. (2024).
   Experimental evidence that increased surface temperature affects
   bioturbation by ants. *J. Anim. Ecol.* 93: 319–332; read as the chapter of
   García Ibarra's 2024 thesis. **[full]**
   https://www.dictionnaire-amoureux-des-fourmis.fr/Noms%20propres/G/Garcia%20Ibara/GARCIA_IBARRA_2024_these.pdf
5. Minter N. J., Franks N. R., Robson Brown K. A. (2012). Morphogenesis of an
   extended phenotype: four-dimensional ant nest architecture. *J. R. Soc.
   Interface* 9: 586–595. **[full]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC3262427
6. Buhl J., Deneubourg J.-L., Grimal A., Theraulaz G. (2005). Self-organized
   digging activity in ant colonies. *Behavioral Ecology and Sociobiology* 58:
   9–17. **[sec]** https://link.springer.com/article/10.1007/s00265-004-0906-2
7. Tschinkel W. R. (2004). The nest architecture of the Florida harvester ant,
   *Pogonomyrmex badius*. *J. Insect Sci.* 4: 21. **[full]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC528881
8. Tschinkel W. R. and co-authors on *Odontomachus brunneus* and
   *Aphaenogaster*, *J. Insect Sci.* **[sec]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC3014808 and
   https://pmc.ncbi.nlm.nih.gov/articles/PMC3281374
9. Rajendran H., Weinberger R., Fonio E., Feinerman O. Colony demographics
   shape nest construction in *Camponotus fellah* ants. *eLife* 100706
   (bioRxiv 2024.07.09.602713). **[sec: page would not load; search summary
   and editors' assessment only]** https://elifesciences.org/articles/100706
10. Avinery R., Aina K. O., Dyson C. J., Kuan H.-S., Betterton M. D., Goodisman
    M. A. D., Goldman D. I. (2023). Agitated ants: regulation and
    self-organization of incipient nest excavation via collisional cues. *J. R.
    Soc. Interface* 20: 20220597. **[full]**
    https://crablab.gatech.edu/pages/publications/pdf/ram_interface_2023.pdf
11. Bruce and co-authors (2019). The digging dynamics of ant tunnels:
    movement, encounters, and nest space. *Insectes Sociaux*. **[sec]**
    https://pred.uni-regensburg.de/id/eprint/27614/
12. Tůma J., Frouz J. (2015). Nest building activity and bioturbation of the
    ant *Lasius niger* (L.). EGU2015-14899. **[full abstract]**
    https://meetingorganizer.copernicus.org/EGU2015/EGU2015-14899.pdf
13. Tschinkel W. R., Rink W. J., Kwapich C. L. (2015). Sequential subterranean
    transport of excavated sand and foraged seeds in nests of the harvester
    ant, *Pogonomyrmex badius*. *PLoS ONE* 10(10): e0139922. **[full]**
    https://pmc.ncbi.nlm.nih.gov/articles/PMC4624972
14. Tschinkel W. R., Seal J. N. (2016). Bioturbation by the fungus-gardening
    ant, *Trachymyrmex septentrionalis*. *PLoS ONE* 11(7): e0158920. **[full]**
    https://pmc.ncbi.nlm.nih.gov/articles/PMC4938500
15. Halfen and Hasiotis, laboratory study of *Pogonomyrmex
    occidentalis*. **[sec: known only through (16)]**
16. Tschinkel W. R. (2015). Biomantling and bioturbation by colonies of the
    Florida harvester ant, *Pogonomyrmex badius*. *PLoS ONE* 10(3): e0120407.
    **[full]** https://pmc.ncbi.nlm.nih.gov/articles/PMC4368782
17. Römer D., Roces F. (2015). Available space, symbiotic fungus and colony
    brood influence excavation and lead to the adjustment of nest enlargement
    in leaf-cutting ants. *Insectes Sociaux* 62: 401–413. **[sec]**
    https://link.springer.com/doi/10.1007/s00040-015-0419-1
18. Henderson G. and co-authors (1989). 31-year record of prairie ant mounds,
    *Psyche* 96. **[sec]**
    https://groups.csail.mit.edu/mac/projects/psyche/96/96-257.html
19. Pielström S., Roces F. (2013). Sequential soil transport and its influence
    on the spatial organisation of collective digging in leaf-cutting ants.
    *PLoS ONE* 8(2): e57040. **[full]**
    https://pmc.ncbi.nlm.nih.gov/articles/PMC3574050
