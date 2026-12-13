# 14 — Where things are kept in a 3D nest

Researched 2026-12-13. Access level is stated per source: **[full]** = full text
read this session, **[abs]** = abstract or repository record read, **[sec]** =
known only through what another paper or a search summary says about it.

## Question

In a real soil nest, at what depth are brood (by stage and season), the queen,
food stores and workers of different ages or tasks? Is there a seasonal
vertical migration with soil temperature?

**This question came up largely empty for *Lasius niger*.** What follows is
mostly from other genera and is labelled as such.

## What is established

### *Lasius*

- In a review of ant thermoregulation the genus *Lasius* is placed among ants
  that rely on **moving brood along temperature gradients** in the nest, in
  underground nests whose temperature is that of the soil, and among genera in
  which a mound surface acts as a solar collector. The review gives no
  *Lasius* numbers, and its sources for the *Lasius* entries are a textbook and
  papers on other species. [E for the general strategy, [?] for *Lasius*
  specifically] (1)
- *L. flavus* depends on direct solar radiation to warm its mound; shaded
  mounds are much cooler; under taller vegetation it builds larger mounds
  using soil from deeper layers. [E] (2, search summary of a primary paper;
  not read)
- *L. niger* under an experimentally heated soil surface puts its chambers
  deeper: the porosity peak moved from 7.6 cm (22 °C surface) to 13.1 cm
  (36 °C by day) and 16.9 cm (48 °C by day), and the shallowest galleries were
  partly refilled. Mid-depth soil was about 22, 25.5 and 26 °C. The authors
  interpret this as the colony sitting where temperature suits brood. Ant and
  brood positions were not recorded; this is inferred from where the space is.
  [E for the architecture, [?] for the inference] (3)
- In field colonies of *L. niger* sampled in summer, intranidal workers were
  collected "from the depth where the first sexual appeared, i.e.,
  approximately 20 cm". [E, incidental] (4, search snippet)
- A 1992 Danish study sampled *L. flavus* mounds in upper and lower halves by
  date to give the vertical distribution of ants and root aphids through the
  year, including winter. The result could not be read (the file is no longer
  at the indexed address). [?] (5)

### Other soil-nesting ants

- ***Pogonomyrmex badius*: a strict vertical division of labour.** About 95% of
  foragers are on the surface (55%) or in the top 20 cm (40%); 82% of unmarked
  nest workers are below 20 cm and make up over 90% of workers below 70 cm;
  about 30% of "transfer" workers range below 20 cm, some to 110–120 cm. Brood
  is in the deepest chambers (about 98% of it, below about 80 cm). Seeds are
  stored at 30 to 80 cm. Workers move up as they age: marked transfer workers
  later appear as foragers. [E] (6)
- *P. badius*: young workers and brood in the bottom third, older workers in
  the upper chambers; worker density rises sharply with depth; when workers
  were spread evenly through an artificial vertical nest, 78% of older workers
  ended in the top two of six chambers. [E] (7)
- *P. badius*: removing or reversing the soil CO₂ gradient changed neither the
  age stratification nor the brood distribution, so CO₂ is not the cue. The
  cue is unidentified. [E] (8)
- *P. badius*: incoming seeds are dropped in the topmost chambers and moved
  down in a wave by other workers to chambers 20 to 80 cm deep. [E] (9)
- ***Pheidole morrisi*: seasonal vertical movement follows temperature, not
  crowding.** Nest temperatures ran 12 to 17 °C in winter and 23 to 33 °C in
  late summer; brood was nearly always in the warmest region. [E] (10,
  abstract as returned by search)
- In general for subterranean ants, queens, workers and brood are mainly in
  intermediate and lower chambers, while upper chambers are empty, used for
  storage, or used seasonally to warm cocoons. [E as a generalisation] (3,
  citing Mikheyev & Tschinkel 2004 on *Formica pallidefulva* and (1))
- *Camponotus mus* moves brood twice daily to track the daily temperature
  cycle. Other genus. [E] (1)
- *Acromyrmex lundii* chose fungus-rearing sites at intermediate CO₂ (about 1
  to 3%) but chose waste sites by temperature and humidity, not CO₂. Other
  genus, fungus grower. [E] (11, search summary)

## What is not known or contested

- **No measurement was found of the depth of brood by stage, of the queen, of
  food, or of workers by age in any *Lasius niger* nest, in any season.**
- **No measurement was found of seasonal vertical migration in *L. niger*,**
  including the depth at which the colony overwinters. The belief that
  colonies retreat below the frost line in winter and bring brood up under
  warm stones or into the mound in spring is general myrmecological lore and
  is unsourced here for this species.
- *L. niger* does not store solid food; where repletes or fed workers sit in
  the nest is unsourced.
- Whether *Lasius* workers stratify by age as *Pogonomyrmex* does is unsourced.
  The *Pogonomyrmex* pattern (old on top, young and brood at the bottom) is the
  only quantified one, from a species with 2 to 3 m nests in sand that
  overwinters without brood.
- The direction of the summer pattern is itself not obvious for a temperate
  species. In warm Florida sand brood is deep. In a cool temperate soil in
  spring the warmest place is the top. The *L. niger* column result (3) says
  only that the colony goes deeper when the surface is hot.
- Whether brood stages are separated vertically (as v1.x separates them in
  rings): unsourced for any species in what was read. The v1.x annuli are a
  horizontal sorting result and have no depth analogue in this evidence.
- The cue for depth is unknown even in the best-studied species (8).

## Implications for the model

- A local rule consistent with the evidence is **thermotaxis by the carrier**:
  a nurse holding brood moves up the local temperature gradient while below a
  preferred temperature and down it while above, and sets brood down where the
  gradient is flat or the preferred value is met. This needs only temperature
  at the ant's position, which `Senses` already offers. It makes vertical
  position an output of the soil temperature profile (note 15), and therefore
  makes the seasonal migration an output too.
- The preferred temperature for brood is a parameter with keeper-consensus
  support only (the knowledge base gives 22 to 25 °C for growth). It should be
  the same curve the development rate already uses (one thermal scalar), not a
  second curve.
- The queen and the workers need no depth rule: the queen-retinue mechanism
  (note 03) and trophallaxis keep nurses and queen near brood. Whether an age
  stratification then appears is a result to be measured, not a target to be
  enforced.
- With the v2.0 temperature field (a fixed surface-warmth term decaying with
  depth) there is no depth at which winter soil is warmer than the surface, so
  no downward winter migration can emerge. The seasonal claim can only be
  tested after the damped annual wave of note 15 is in.

### Candidate validation targets

There is no *L. niger* number to fix in advance for this question. What can be
fixed:

| Quantity | Target | Source |
|---|---|---|
| Chamber centroid against surface temperature | Deeper under a hot surface: 7.6, 13.1, 16.9 cm for 22, 36, 48 °C daytime surface means, at equal maximum depth | *L. niger* (3) |
| Brood position against temperature | Brood found in the warmest available region when the nest is below the preferred range | *Pheidole morrisi* (10); other genus, direction only |
| Seasonal shift | Mean depth of brood and nurses follows the soil temperature profile, not local crowding | *Pheidole morrisi* (10); other genus, direction only |
| Foragers shallow | Majority of foragers in the uppermost part of the nest or outside | *P. badius* (6): 95% above 20 cm; other genus, direction only |
| Control | With carrier thermotaxis switched off (type-blind and temperature-blind carrying), depth of brood must not track the thermal profile | follows from the rule |

Invention that must be declared free: any preferred depth; any winter depth;
any age-to-depth mapping; the thermotaxis gain and the width of the acceptable
temperature band.

## Sources

1. Kadochová Š., Frouz J. (2014). Thermoregulation strategies in ants in
   comparison to other social insects, with a focus on red wood ants (*Formica
   rufa* group). *F1000Research* 2: 280. **[full]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC3962001
2. Study of *Lasius flavus* mound temperature and solar radiation, as returned
   by search. **[sec]** https://www.pubmed.gov/27882432/
3. García Ibarra F., Jouquet P., Bottinelli N., Bultelle A., Monnin T. (2024).
   Experimental evidence that increased surface temperature affects
   bioturbation by ants. *J. Anim. Ecol.* 93: 319–332; read as the thesis
   chapter. **[full]**
   https://www.dictionnaire-amoureux-des-fourmis.fr/Noms%20propres/G/Garcia%20Ibara/GARCIA_IBARRA_2024_these.pdf
4. *Lasius niger* field sampling paper returned by search (title not
   retrieved). **[sec]** https://pmc.ncbi.nlm.nih.gov/articles/PMC7320190
5. Godske L. (1992). Paper on *Lasius flavus* nests and their aphids (title
   not retrieved). *Entomologiske Meddelelser* 60. **[sec; fetch returned 404]**
   https://samlinger.snm.ku.dk/digitale-ressourcer/entomologiske-meddelelser/bind-60/godske__l._1992.pdf
6. Tschinkel W. R., Hanley N. (2017). Vertical organization of the division of
   labor within nests of the Florida harvester ant, *Pogonomyrmex badius*.
   *PLoS ONE* 12(11): e0188630. **[full]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC5705139
7. Tschinkel W. R. (2004). The nest architecture of the Florida harvester ant,
   *Pogonomyrmex badius*. *J. Insect Sci.* 4: 21. **[full]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC528881
8. Tschinkel W. R. (2013). Florida harvester ant nest architecture, nest
   relocation and soil carbon dioxide gradients. *PLoS ONE* 8(3): e59911.
   **[full]** https://pmc.ncbi.nlm.nih.gov/articles/PMC3610692
9. Tschinkel W. R., Rink W. J., Kwapich C. L. (2015). Sequential subterranean
   transport of excavated sand and foraged seeds in nests of the harvester
   ant, *Pogonomyrmex badius*. *PLoS ONE* 10(10): e0139922. **[full]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC4624972
10. Murdock T. C., Tschinkel W. R. (2015). The life history and seasonal cycle
    of the ant, *Pheidole morrisi* Forel, as revealed by wax casting. *Insectes
    Sociaux* 62: 265–280. **[sec: abstract as returned by search]**
    https://www.bio.fsu.edu/~tschink/publications/2015-morrisi.pdf
11. Römer D., Bollazzi M., Roces F. (2017), *PLoS ONE*, on CO₂ and
    fungus-rearing site choice, and a later paper by the same authors on waste
    disposal, both as summarised by search. **[sec]** https://doi.org/10.1371/journal.pone.0174597
