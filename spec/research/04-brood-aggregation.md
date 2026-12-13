# 04 — Brood aggregation: what holds the pile together and where it forms

Researched 2026-12-13. **[full]** = full text (or the relevant passages of it)
read this session, **[abs]** = abstract or repository record, **[sec]** = known
only through another paper or a search summary.

## Question

Why does brood sit in a pile? Brood pheromone or odour, contact chemistry,
thermal and humidity preference, nurses returning items. Do workers orient to
brood from a distance? (The Sendova-Franks differential-diffusion sorting
result is already in hand; this note is about cohesion and placement. v1.x
steers nurses, diggers and the queen to a global average brood position.)

## What is established

- Ant brood is not kept in cells; it is "reared in piles", and "nurse workers
  continually adjust the location of brood within nests to ensure optimal
  microclimatic conditions". The pile is something workers *maintain*, item by
  item. [E] general (1)
- Retrieving and tending brood is a worker's first priority — ahead of tending
  the queen — and after disturbance the first thing workers do is secure
  brood. The review cites this to Lenoir (1981) on *L. niger* among others.
  [E] (1, citing Lenoir 1981 which I did not see)
- *L. niger* workers discriminate brood classes when retrieving: larva vs
  pupa, small vs large larva, egg vs larva. So type-specific handling, the
  input to sorting, is supported for this species. [E] (1, table entry citing
  Lenoir 1981)
- Chemical attraction to brood: proposed by Wheeler; "worker attraction
  towards conspecific brood odors" was demonstrated in army ants (*Neivamyrmex*,
  *Eciton*), then *Atta cephalotes*, *Myrmica rubra* and *Solenopsis invicta*.
  [E] for those species (1)
- But specific "brood pheromones" in ants are contested: the identification of
  triolein as the *S. invicta* pupal pheromone, and a claimed larval
  pheromone, were later judged inaccurate, and the existence of ant brood
  pheromones in the strict sense was argued against (unreliable assays, no
  species specificity; ants readily adopt foreign and even other-species
  brood). [?] (1)
- What does hold up: the presence of brood changes adult behaviour and
  physiology, and "this inhibition can be caused by larval contact odors
  alone" — i.e. the demonstrated channel is contact chemistry on the brood
  surface. [E] other species (1)
- Brood surface chemistry in *L. niger*: queen-laid eggs carry the queen's
  cuticular pheromone 3-MeC31 at about 9× the worker proportion, and it is also
  reported on cocoons; it is of very low volatility. Eggs and cocoons are
  therefore chemically labelled by contact. [E] (2)(3)
- Brood-tenders of *L. niger* have an intrinsic tendency to form one dense,
  stable cluster (low probability of leaving), unlike foragers; and marked
  ground speeds clustering. A stable nurse cluster is a place where returned
  brood accumulates. [E] (4)
- Physical cohesion: small larvae of *Camponotus floridanus* clump by means of
  cuticular body hairs (title-level knowledge only). [E] other species (5,
  [sec]). *L. niger* eggs are sticky and carried in clumps. [C] (knowledge
  base §6; no primary source found this session)
- Where the pile goes — temperature: *Camponotus mus* nurses shuttle brood on a
  daily rhythm between ~30.8 °C (midday) and ~27.5 °C (night); *Acromyrmex
  heyeri* workers carrying brood on a 10–37 °C gradient settled it at ~21–24 °C;
  a review lists *Lasius* with *Myrmica* among genera that relocate brood along
  thermal gradients. [E] other species; [?] for *L. niger* values (6)(7)
- Where the pile goes — field observation for *L. niger*: larvae and pupae
  were in upper chambers ~20 cm deep in summer. [E] (8)
- Where the pile does *not* go: *Myrmica rubra* colonies prevented from
  removing corpses moved them away from the brood, to nest corners. Brood and
  refuse repel each other spatially. [E] other species (9)
- Humidity: leaf-cutting ants place their fungus (not brood) in the most humid
  chamber available (33–98% RH offered). No brood-humidity study was found for
  any *Lasius*. [E] other species only (10)

## What is not known or contested

- **Whether *L. niger* workers orient to brood from beyond contact range:
  nothing found.** Distance attraction to brood odour is reported for army
  ants, *Atta*, *Myrmica* and fire ants, and the fire-ant case is itself
  disputed (1: "but see Walsh and Tschinkel 1974", whose title is "Brood
  recognition by contact pheromone…").
- No brood pheromone has been chemically identified in any *Lasius*; none of
  the sources found tests a volatile brood signal in *L. niger*.
- No *L. niger* preferred brood temperature or humidity was found. The
  knowledge base's "use brood placement as the humidity readout" is keeper
  consensus [C].
- I could not obtain Lenoir (1981), "Brood retrieving in the ant, *Lasius
  niger* L." (*Sociobiology*) itself; its retrieval order is not confirmed.

## Implications for the model

The literature points away from "a brood odour field that ants climb" as the
*primary* mechanism for this species, and towards a pile that is a by-product
of local carrying rules. A rule set that needs no global and no long-range
sense:

1. **Pick-up:** a nurse who touches a brood item that is not in contact with
   other brood (or whose local microclimate is outside tolerance) picks it up.
   Contact recognition of item type is supported (1).
2. **Put-down:** a carrying nurse sets the item down with a probability that
   rises with the amount of brood she is touching, and with how well the local
   temperature (through the one `thermal` scalar and `tempAt()`, which is
   environment and fair game) matches the stage's preference. This is the
   classic local aggregation rule; it produces one pile because nurse clusters
   are themselves stable (4), and it moves the pile when the thermal field
   moves (6)(7).
3. **Where it forms** is then decided by: where the queen lays (eggs appear at
   her feet), where nurses cluster (marked ground, note 02), the thermal field,
   and avoidance of refuse (9). None requires an average position.
4. **Diggers and the queen** do not need the pile's coordinates either: the
   queen stays where she is being attended; diggers respond to local crowding.
5. **If a short-range brood odour is added** (say 1–3 cm, to let a nurse find a
   pile she is next to but not touching), it is borrowed from other genera and
   contested even there. Declare the radius and decay [FREE], keep it short,
   and run the control with it off — if the pile still forms by contact rules
   alone, drop it.

Free parameters [FREE]: pick-up and put-down probability curves, stage thermal
preferences (no *L. niger* data), any brood-odour radius, refuse-avoidance
strength.

## Sources

1. Schultner E, Pulliainen U (2020). Brood recognition and discrimination in
   ants. *Insectes Sociaux* 67:11–34.
   https://epub.uni-regensburg.de/44736/1/Schultner-Pulliainen2020_Article_BroodRecognitionAndDiscriminat.pdf
   [full — relevant passages and tables read. The primary papers it cites
   (Lenoir 1981; Watkins & Cole 1966; Robinson & Cherrett 1974; Brian 1975;
   Glancey et al. 1970; Walsh & Tschinkel 1974; Bigley & Vinson 1975; Vander
   Meer 1983; Morel & Vander Meer 1988; Villalta et al. 2015) were **not** read;
   they are named here only as this review names them.]
2. Holman L, Jørgensen CG, Nielsen J, d'Ettorre P (2010). Identification of an
   ant queen pheromone regulating worker sterility. *Proc R Soc B*
   277(1701):3793–3800. https://pmc.ncbi.nlm.nih.gov/articles/PMC2992706 [full]
3. Holman L (2010). Queen pheromones: the chemical crown governing insect
   social life. *Commun Integr Biol* 3(6):558–560.
   https://pmc.ncbi.nlm.nih.gov/articles/PMC3038062 [full]
4. Depickère S, Fresneau D, Deneubourg JL (2004). *Insectes Sociaux* paper on
   aggregation of *L. niger* brood-tenders vs foragers,
   https://link.springer.com/article/10.1007/s00040-003-0719-8 ; and the
   ground-marking result of the same group. [abs via search records]
5. Wang Y, Zuber R, Laudahn A et al. (2017). Cuticular body hairs mediate
   clumping of small *Camponotus floridanus* larvae. *Arthropod Struct Dev*
   46:108–115. Seen only in the reference list of (1). [sec; **other species**]
6. Frontiers in Behavioral Neuroscience (2016), circadian thermal preference
   and brood translocation in *Camponotus mus* (authors not captured).
   https://www.frontiersin.org/articles/10.3389/fnbeh.2016.00073/full [abs via search record; **other species**]
7. *Insectes Sociaux* (2002) study of brood relocation on a thermal gradient in
   *Acromyrmex heyeri* (authors not captured),
   https://link.springer.com/article/10.1007/s00040-002-8295-x ; and the
   F1000Research review "Thermoregulation in social insects",
   https://f1000research.com/articles/2-280 [abs/sec via search records; **other species**]
8. Okrutniak M, Rom B, Turza F, Grześ IM (2020). Body size differences between
   foraging and intranidal workers of the monomorphic ant *Lasius niger*.
   *Insects* 11(7):433. https://pmc.ncbi.nlm.nih.gov/articles/PMC7411844 [full, methods]
9. Diez L, Lejeune P, Detrain C (2014). Keep the nest clean: survival
   advantages of corpse removal in ants. *Biol Lett*.
   https://pmc.ncbi.nlm.nih.gov/articles/PMC4126623 [abs via search record; **Myrmica rubra**]
10. Roces F, Kleineidam C (2000). Humidity preference for fungus culturing by
    workers of the leaf-cutting ant *Atta sexdens rubropilosa*.
    https://link.springer.com/article/10.1007/PL00001728 [abs via search record; **other species**]
