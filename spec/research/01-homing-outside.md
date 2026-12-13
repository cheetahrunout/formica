# 01 — Homing and orientation outside the nest

Researched 2026-12-13. Access level is stated per source: **[full]** = full text
read this session, **[abs]** = abstract or repository record read, **[sec]** =
known only through what another paper or a search summary says about it.

## Question

How do *Lasius niger* foragers find their way home, and what replaces v1.x's
"every worker knows where the entrance is"? Path integration, visual landmarks
and memory, trail pheromone, home-range marking; what happens when cues
conflict; how far they forage.

## What is established

- *L. niger* foragers form route memories after very few visits; when route
  memory and trail pheromone point different ways, memory wins after a single
  previous visit to the food. [E] (1)(2)
- Pheromone alone is a weak guide at a branch: about 70% of naive foragers took
  the strongly marked arm of a bifurcation. [E] (1, as summarised in search
  results; number not checked against full text)
- Memory and pheromone are synergistic rather than rivals: experienced ants
  walk faster and straighter when the pheromone agrees with their memory, and
  treat it as "reassurance"; ants that leave a marked path with a route memory
  reduce their own deposition. [E] (2)(3)
- Visual landmarks and pheromone trails are "approximately equally useful" for
  relocating a food source, and complementary. On a fresh trail made by 500 ant
  passages, 77% of foragers walked the correct way vs 31% of controls. [E] (4)
- In a Y-bridge study against the Argentine ant, many *L. niger* foragers
  switched quickly to individual orientation by memory of environmental
  (visual) cues, and reliance on the chemical trail fell with the number of
  trips made; Argentine ants stayed on chemical cues. [E] (5)
- With no pheromone trail present, fed *L. niger* returned to the nest through
  a maze using local visual cues. [E] (6)
- Light level matters: in darkness *L. niger* "learned poorly or not at all";
  as light falls ants rely less on visual memory and more on pheromone, and
  they deposit more pheromone in dim light and darkness ("copy when
  uncertain"). The species forages day and night. [E] (7)
- Trail pheromone is short-lived: mean lifetime estimated at 47 min; foragers
  at a 1 M sugar source laid 43% more marks than at 0.05–0.1 M; trail laying
  per forager declines over a recruitment episode. [E] (8)
- Home-range marking is real, passive and persistent. It is cuticular
  hydrocarbon left by the tarsi of walking ants ("footprints"), with no active
  laying behaviour; it is non-volatile and long-lasting, unlike trail
  pheromone. [E] (2)(9)
- The marking forms a density gradient falling away from the nest because
  traffic is densest near the entrance. Scouts use the local level of marking
  to judge distance from the nest indirectly and tune trail-laying to it. [E]
  (2)(9)(10)
- Quantities (SPME, 5 min rubbing): 71.0 ng on inner nest walls, 15.6 ng at the
  entrance, 17.1 ng in the foraging arena. Entrance and arena were *not*
  chemically distinguishable; the n-alkane fraction rises from 6.6% (cuticle)
  to 29.4% (outside). The authors conclude ants "perceive the vicinity of their
  nest through an increased level of home-range marking rather than through
  qualitative changes in chemical marks". [E] (9)
- The marking is a home-range mark, not a territorial one: it gives residents
  no edge over intruders, and it is at best weakly colony-specific (only via
  the methyl-branched alkanes). It strengthens recruitment along marked paths.
  [E] (9)(11)
- Foraging distance: no measured field foraging radius for *L. niger* was
  found. Nearest evidence: field nests of 40–60 cm diameter with neighbouring
  colonies ≥ 3 m apart (12); in the related North American *L. neoniger*,
  workers were most successful retrieving prey within ~15–20 cm of an entrance
  and a colony's many entrances averaged 37.7 cm apart, i.e. the colony brings
  the entrance to the food rather than the forager to a single entrance. [E]
  for *L. neoniger* (13); *L. niger* radius [?].

## What is not known or contested

- **Path integration in *L. niger*: nothing found.** A targeted search returned
  only desert-ant (*Cataglyphis*) work. It is generally held that ants have a
  path integrator, and I believe that is true of *Lasius* too, but I found no
  source for *L. niger* this session — unsourced, treat as [?].
- Whether pheromone helps route learning is contested: Czaczkes-group studies
  (2016, 2024) are reported in search summaries as finding no effect of
  pheromone on learning (14, [sec]).
- A rotating-table study found ants stay on a pheromone trail and use the
  visual panorama to decide which *direction* along it leads home (15, [abs];
  I could not confirm the species from the record — do not cite as *L. niger*
  without checking).
- Trail pheromone carries no polarity of its own as far as I found; nothing
  located this session says a *L. niger* trail tells an ant which end is the
  nest. Unsourced.
- Field foraging range in metres for *L. niger*, and whether it uses satellite
  entrances as *L. neoniger* does: not found.

## Implications for the model

A local rule set consistent with the above:

1. **Outbound, the ant builds her own memory.** The evidence for *L. niger* is
   route memory tied to what she can see, not a home vector. The cheapest
   honest implementation is a per-ant remembered path (or a compressed version
   of it) that she can retrace. Calling this "path integration" would be
   invention for this species; calling it "route memory" is supported (1)(5)(6).
   The memory's accuracy should degrade in the dark (7).
2. **Inbound, three local cues, in the order the literature ranks them:** own
   route memory first; trail pheromone as confirmation and as the fallback for
   ants without a memory (naive recruits follow it ~70% correctly at a branch);
   and home-range marking as a *slow scalar field* that is densest at the
   entrance. An ant with no memory and no trail can climb the footprint
   gradient — this is the literature-backed version of "homing by gradient",
   and it is the right repair for idle ants stranded on the surface.
3. **Home-range marking is a deposit, not a broadcast.** Each step by any ant
   outside adds a small amount to the cell; it decays slowly (much slower than
   the ~47 min trail). The gradient then emerges from traffic. Nothing about
   the entrance needs to be special-cased — which also fixes the "arrival is a
   point" trap, because the gradient plateaus over a region.
4. **Conflict rule:** memory beats pheromone after one visit; agreement speeds
   the ant up; disagreement makes her lay less.
5. **Light as an environmental input** (like `ambient`): low light shifts
   weight from memory to pheromone and raises deposition.

Free parameters that must be declared [FREE]: the decay time of home-range
marks (literature says only "long lasting"); the per-step deposit; the
perception threshold; the form and capacity of route memory; any home-vector
component; the foraging radius. The 47 min trail lifetime, the 70% branch
accuracy, the 4–5× nest:outside marking ratio and the "one visit" memory
dominance are available as targets rather than inputs.

## Sources

1. Grüter C, Czaczkes TJ, Ratnieks FLW (2011). Decision making in ant foragers
   (*Lasius niger*) facing conflicting private and social information. *Behav
   Ecol Sociobiol* (volume and pages not captured).
   https://link.springer.com/doi/10.1007/s00265-010-1020-2 [abs, via search record]
2. Czaczkes TJ, Grüter C, Jones SM, Ratnieks FLW (2012). Uncovering the
   complexity of ant foraging trails. *Commun Integr Biol* 5(1):78–80.
   https://pmc.ncbi.nlm.nih.gov/articles/PMC3291321 [full]
3. Czaczkes TJ et al. (2011). *Biology Letters* paper reporting that trail
   pheromone and route memory act synergistically (exact title and author list
   not captured this session).
   https://pmc.ncbi.nlm.nih.gov/articles/PMC3130237 [abs, via search record]
4. Evison S et al. (2008). Combined use of pheromone trails and visual
   landmarks by the common garden ant *Lasius niger*. *Behav Ecol Sociobiol*
   (full author list, volume and pages not captured).
   https://link.springer.com/article/10.1007/s00265-008-0657-6 ; repository
   copy https://sro.sussex.ac.uk/id/eprint/29656/ [abs, via search record]
5. Aron S, Beckers R, Deneubourg JL, Pasteels JM (1993). Memory and chemical
   communication in the orientation of two mass-recruiting ant species.
   *Insectes Sociaux* 40(4):369–380.
   https://dipot.ulb.ac.be/dspace/bitstream/2013/19097/1/015AronInsectesSociaux93.pdf [abs, via search record; PDF returned 503]
6. Sakiyama T, Gunji YP (2013). Garden ant homing behavior in a maze task based
   on local visual cues. *Insectes Sociaux* 60:155–162.
   https://link.springer.com/doi/10.1007/s00040-012-0279-x [abs, via search record]
7. Jones S, Czaczkes TJ, Gallager AJ, Oberhauser FB, Gourlay E, Bacon JP (2019).
   Copy when uncertain: lower light levels increase trail pheromone depositing
   and reliance on pheromone trails in ants. *Anim Behav* 156:87–95.
   https://agris.fao.org/search/fr/records/65deb3b47c7033e84beb83b2 [abs]
8. Beckers R, Deneubourg JL, Goss S (1993). Modulation of trail laying in the
   ant *Lasius niger* and its role in the collective selection of a food
   source. *J Insect Behav* 6:751–759.
   https://link.springer.com/article/10.1007/BF01201674 [abs, via search record]
9. Lenoir A, Depickère S, Devers S, Christidès JP, Detrain C (2009).
   Hydrocarbons in the ant *Lasius niger*: from the cuticle to the nest and
   home range marking. *J Chem Ecol* 35:913–921.
   https://insectes-sociaux.univ-tours.fr/dictionnaire-amoureux-des-fourmis/Publications/2009-Lenoir-JCE-withSuppl.pdf [full]
10. Devigne C, Detrain C (2006). How does food distance influence foraging in
    the ant *Lasius niger*: the importance of home-range marking. *Insectes
    Sociaux* 53:46–55. DOI 10.1007/s00040-005-0834-9; found at
    https://springerlink.bibliotecabuap.elogim.com/content/pdf/10.1007/s00040-005-0834-9.pdf [abs, via search record; also as described in (9)]
11. Devigne C, Detrain C (2002). Collective exploration and area marking in the
    ant *Lasius niger*. *Insectes Sociaux* 49:357–362. Known here only as cited
    and described in (9), plus the authors' 2002 conference poster at
    https://dictionnaire-amoureux-des-fourmis.fr/Noms%20propres/Publis/2002/Actes-Colloques-Insectes-Sociaux-Vol15-Devigne-Detrain.pdf [sec]
12. Okrutniak M, Rom B, Turza F, Grześ IM (2020). Body size differences between
    foraging and intranidal workers of the monomorphic ant *Lasius niger*.
    *Insects* 11(7):433. https://pmc.ncbi.nlm.nih.gov/articles/PMC7411844 [full, methods only used]
13. Traniello & Levings (1986). *Oecologia* paper on nest-entrance dispersion
    and foraging in *Lasius neoniger* (exact title not captured).
    https://link.springer.com/article/10.1007/BF00377064 [abs, via search record; **other species**]
14. Czaczkes TJ et al. (2016). *PLoS ONE* — route learning with pheromone
    separated from route confinement.
    https://epub.uni-regensburg.de/33590/1/journal.pone.0149720.PDF ; and a
    2024 *Insectes Sociaux* paper at
    https://link.springer.com/10.1007/s00040-024-00995-y [sec — search summaries only]
15. Minoura M et al. (2016). Rotating panoramic view: interaction between
    visual and olfactory cues in ants. *R Soc Open Sci*.
    https://doaj.org/article/79db5b2021bd4c25af5b25f2dabc140e [abs, via search record; species unconfirmed]
