# 06 — Phenology of food: honeydew and prey through the year

Researched 2026-12-13. **[full]** = full text read this session, **[abs]** =
abstract or repository record, **[sec]** = known only through another paper or
a search summary.

## Question

When is honeydew available to a temperate *Lasius niger* colony, when is
protein scarce, and how do aphid colonies build and collapse? v1.x drives food
supply directly from air temperature, on its own curve.

## What is established

- **Aphid populations do not track temperature; they rise and then crash in
  midsummer while it is still warm.** On temperate crops, numbers go from peak
  to local extinction within days soon after midsummer (around mid-July in the
  UK) and recover about 6–8 weeks later. Causes: declining nutritional quality
  of the host plant and rising natural-enemy pressure; processes: emigration of
  winged aphids, lower birth rate, higher mortality. Rainstorms can trigger it
  but weather is not a consistent factor. Evidence for the same crash on wild
  grasses and forbs is described as anecdotal. [E] (1)
- The crash onset in potato aphids was linked to changes in phloem amino acid
  composition, with reduced fecundity during the crash. [E] (2)
- Cereal aphids: more than 100 per tiller by late June / early July, then an
  abrupt decline from host senescence and fungal disease. [E] (3, [sec])
- Tree aphids (sycamore aphid): the seasonal cycle of reproduction follows leaf
  amino acids and is depressed by the aphids' own density — a two-peaked year
  with a summer trough. [E] (4, [sec])
- **A system *L. niger* actually tends, followed weekly in the field**
  (*Metopeurum fuscoviride* on tansy, Bavaria, 178 plants, 6 May–31 Oct 2014):
  first colonisation in calendar week 20 (mid-May); plant occupancy plateaued
  for about four weeks at a maximum of 45.5% of plants from week 26 (late June)
  to week 28 (mid-July); the last new colonisation was in week 28; extinctions
  peaked in weeks 27 and 30; few plants were still occupied by week 36 (early
  September); the last colony died out in week 44 (end of October). Later in
  the season and after heavier rain, colonisation fell and extinction rose.
  Tending by *L. niger* raised the chance an aphid colony established; larger
  aphid colonies were less likely to be wiped out by predators. [E] (5)
- Honeydew yield per aphid is set by aphid species and host plant, not directly
  by weather: *Aphis fabae* produced ~110 µg per aphid per hour on tansy, about
  twice its output on broad bean or fat hen, and up to ~150 µg/aphid/h on
  creeping thistle. (The knowledge base already holds the 46–880 µg/aphid/h
  range across four tansy aphids.) [E] (6, [abs via search record])
- Plant water status matters: aphids on drought-stressed plants commonly
  produce less honeydew. Warming altered honeydew sugar composition and made
  ants less likely to tend in one field experiment; in a lab study, a rise to
  26 °C reduced the honeydew benefit to tending *L. niger*. [E]/[?] (7, [sec])
- Colony *demand* is seasonal too: larval number changes through the year;
  sugar is thought especially valuable at spring emergence as worker fuel;
  larvae raise the colony's protein requirement and colonies with larvae
  up-regulate protein foraging. *L. niger* colonies with larvae reduced the
  growth of the aphid colonies they tended. [E] (8)
- *L. niger* uses the same aphids as prey on occasion, and predation on tended
  aphids rises sharply when another sugar source is available (already in the
  knowledge base). [E] (8)(9, [sec])
- Flying-insect biomass in the temperate zone rises with accumulated heat and
  is more sharply peaked than in the tropics (Swedish Malaise-trap network).
  [E] general (10, [sec])
- Seasonal nutrient regulation is documented in fire ants: summer colonies
  collect more as food becomes unbalanced; autumn colonies do not. [E] other
  species (11, [sec])

## What is not known or contested

- **No field time series of honeydew or prey intake by *L. niger* across a
  season was found.** No May–October counts of tending workers, no measured
  proportions of honeydew to prey in the diet. This question came up largely
  empty for the species itself; the picture above is assembled from aphid
  ecology and one tended system.
- Whether the midsummer crash applies to the root aphids and tree aphids a
  garden *L. niger* colony relies on is not established; (1) calls the evidence
  for natural vegetation anecdotal. Ant tending itself changes aphid
  persistence (5), so tended colonies may crash later or less.
- I believe *L. niger* keeps root aphids underground and overwinters aphid eggs
  (the knowledge base says so); I found no source this session — unsourced.
- A seasonal curve of ground-arthropod prey for central/western Europe that
  could be used quantitatively was not found. One study in two other ant
  species found no sustained seasonal shift in preferred macronutrient (12,
  [sec]).

## Implications for the model

1. **A single temperature curve for food is contradicted for honeydew.** The
   one robust result is that aphids peak in late June–mid-July and collapse in
   high summer when temperature is at its maximum. Driving honeydew from air
   temperature puts the peak in the wrong place and removes the midsummer
   sugar gap.
2. **Food supply is environment, and may be driven globally** — the one rule
   forbids ants reading totals, not the world having seasons. But it should be
   declared as phenology with named parts:
   - *Honeydew sources as patches with their own life cycle*: appear from
     mid-May, grow, persist a few weeks, go extinct; new patches stop appearing
     after mid-July; a possible smaller autumn recovery ~6–8 weeks after the
     crash (1). Per-patch yield = aphid number × per-aphid rate (46–880
     µg/aphid/h by species/host).
   - *Local feedbacks that need no global*: a patch tended by ants is more
     likely to establish and less likely to be lost to predators (5); ants
     with larvae to feed take more from it (8). These are interactions at the
     patch.
   - *Prey*: arthropod activity rising with accumulated heat (10). This part
     may reasonably stay temperature-linked — through day-degrees, not
     instantaneous air temperature — and is the weaker-sourced half.
3. **Scarcity windows worth reproducing:** sugar is short in early spring
   before aphid colonies build (mid-May in Bavaria) and again after the
   midsummer crash; protein demand peaks with larvae in May–August, which
   overlaps the honeydew peak only in its first half.
4. **Day-of-year vs temperature:** aphid phenology is driven by host-plant
   quality, which follows plant development. With `CFG.SEASON.YEAR` rescaled
   (the thermal-year sweep), the patch calendar must be expressed as a fraction
   of the year or in accumulated day-degrees, and that choice is a declared
   modelling decision, not a literature result.

Free parameters [FREE]: patch density, patch lifetime distribution, the size
and timing of any autumn recovery, the prey curve, rain-driven extinction, the
coupling of tending to patch persistence. Dates above come from one site and
one year (5) and from UK crops (1); treat them as targets with wide ranges.

## Sources

1. Karley AJ, Parker WE, Pitchford JW, Douglas AE (2004). The mid-season crash
   in aphid populations: why and how does it occur? *Ecol Entomol* 29:383–388.
   https://katalog.lib.cas.cz/KNAV/EdsRecord/edsair,edsair.doi...........84bb42893ec9e4bc8a0491dde7e4436d
   [abs via catalogue records; author order differs between records]
2. Karley and colleagues (2003). Causes and processes of the midsummer
   population crash of the potato aphids *Macrosiphum euphorbiae* and *Myzus
   persicae*. *Bull Entomol Res*.
   https://resolve.cambridge.org/core/journals/bulletin-of-entomological-research/article/causes-and-processes-of-the-midsummer-population-crash-of-the-potato-aphids-macrosiphum-euphorbiae-and-myzus-persicae-hemiptera-aphididae/9E2CBE7D577341483D15486EA9E39252 [abs via search record]
3. A PLOS One study of cereal aphids, surfaced in search (authors and title not
   captured; most likely https://pmc.ncbi.nlm.nih.gov/articles/PMC4153587 —
   verify before citing). [sec]
4. Dixon and colleagues on the sycamore aphid *Drepanosiphum platanoides*,
   surfaced in search (https://ora.ox.ac.uk/objects/uuid:3821e191-928d-4078-9839-c62e04914446/files/rc247dv61z
   is a 2019 sycamore study citing it — verify before citing). [sec]
5. Senft M, Weisser WW, Zytynska SE (2017). Habitat variation, mutualism and
   predation shape the spatio-temporal dynamics of tansy aphids. *Ecol Entomol*
   42:389–401.
   https://www.lss.ls.tum.de/fileadmin/w00bds/toek/05_Publikationen/PDF_Mittarbeiter/PDF_Sharon/2017-02SZ.pdf [full — abstract, methods and results read]
6. *Eur J Entomol* 102(2):155–160 (2005), honeydew production of *Aphis fabae*
   on different host plants (authors not captured).
   https://doi.org/10.14411/eje.2005.025 [abs via search record]
7. Search-surfaced records, not read: drought and honeydew, warming and ant
   tending on milkweed aphids (https://par.nsf.gov/biblio/10379663); 26 °C and
   *L. niger* honeydew benefit
   (https://agris.fao.org/search/en/records/65dec34c7c7033e84bebbefb). [sec]
8. Oliver TH, Leather SR, Cook JM (2012). Ant larval demand reduces aphid
   colony growth rates in an ant-aphid interaction. *Insects* 3(1):120–130.
   https://pmc.ncbi.nlm.nih.gov/articles/PMC4553619 [full. Its seasonal
   statements cite Hölldobler & Wilson 1990, Dussutour & Simpson 2009, Sudd &
   Sudd 1985, Stadler & Dixon 2008 and Banks 1962, none of which I read.]
9. Offenberg J (2001). *Behav Ecol Sociobiol* — sugar, prey and aphid tending
   in *Lasius niger*. https://link.springer.com/doi/10.1007/s002650000303 ;
   https://antbase.net/pdf/offenberg-2001.pdf [sec; already in the knowledge base]
10. Malaise-trap study of flying-insect biomass in Sweden and Madagascar
    (authors not captured), surfaced at
    https://pmc.ncbi.nlm.nih.gov/articles/PMC11285739 — verify before citing. [sec]
11. Seasonality directs contrasting food collection behavior and nutrient
    regulation strategies in ants. *PLoS ONE* (2011; authors not captured).
    https://pmc.ncbi.nlm.nih.gov/articles/PMC3180453 [sec; **Solenopsis invicta**]
12. *Scientific Reports* (2024) on seasonal nutrient preferences of temperate
    ants (authors not captured).
    https://www.nature.com/articles/s41598-024-56133-y ;
    https://pmc.ncbi.nlm.nih.gov/articles/PMC10923885 [sec]
