# 19 — Nest entrances, queen size and brood size

Researched 2026-12-13 for three decisions due before phase 1 (OPEN-DECISIONS
D2, D3, D9). **[full]** = full text read, **[abs]** = abstract or record,
**[sec]** = known only through a search summary. Much of what was found is
weak; it is labelled as such rather than promoted.

## Question

1. How many entrances does a *Lasius* nest have, where are they, and how wide
   is the opening?
2. How big is an *L. niger* queen, especially her width, which the founding
   shaft and chamber must pass?
3. How big are eggs, larvae and pupae (cocoons), so that brood items can
   occupy space in a 3D nest?

## What is established

### Entrances

- ***Lasius neoniger* colonies are polydomous with many entrances.** Multiple
  nest entrances are spread through each colony's foraging area, spaced on
  average 37.7 ± 3.3 cm apart (n = 115), and the number of entrances per colony
  rises with foraging activity, read by the authors as territorial expansion.
  Other species of the genus. [sec] (1)
- ***L. neoniger* galleries are round tubes 1.5–5.0 mm across**; chambers bulge
  to 10–20 mm; nests sit mostly in the top 0.3 m with a few galleries to about
  0.7 m. No surface-opening diameter is given. [sec] (2, also note 11)
- ***L. niger* mounds** measured near Kyiv average about 34–35 cm across and
  23–24 cm high; another study gives 10–47 cm (median 19 cm). Densities reach
  more than 30 nests per 100 m², up to 108. *L. niger* also forms nest
  complexes with low aggression between nests. [sec] (3)(4)(5)
- **No measured *L. niger* entrance diameter or entrance count was found.**
  The nearest proxy is gallery width: 1.5–5.0 mm in *L. neoniger* (2) and
  1.7–3.7 mm tunnels in *Lasius* (note 11).

### Queen

- **Seifert (1992), *L. niger* queens, in µm, mean ± SD (n)** [E] (7, read
  from the OCR text layer of the scanned PDF):
  - head length HL 1430.1 ± 40.9 (37); head width HW 1617.3 ± 50.0 (37);
  - mesosoma length 3011.3 ± 116.4 (122);
  - mesosoma height / length 0.5984 ± 0.0170 (122), so mesosoma height is
    about 1.80 mm (arithmetic).
  The OCR prints the mesosoma measures as "AL" and "AH"; the methods section
  defines them as ML (maximum mesosoma length) and MH (mesosoma height), and
  the values fit ("Mesosoma: very high"; the flat-mesosoma *L. brunneus*
  queen has MH/ML 0.46). Reading "AL" as ML is mine.
- AntWiki gives HW 1.54–1.82 mm for *L. niger* queens, consistent with the
  above. [sec] (6)
- **Mesosoma width is not given for *L. niger*.** In another species of the
  subgenus Seifert gives MW/ML 0.632 (a single *L. lasioides* lectotype); and
  mesosoma width varies more than other measures in *Lasius* and *Formica*
  queens [sec] (8). Applying 0.632 to *L. niger* would give about 1.9 mm —
  an estimate, not a measurement.
- *L. niger* workers, same source: HL 981.4 ± 72.7 µm (206), HL/HW
  1.0594 ± 0.0214 (153), so worker head width about 0.93 mm (arithmetic). [E]
  (7)
- **Total length** (added the same day): published measurements of *L. niger*
  queens range 6.6–10 mm, with one paper giving 9.66 mm, per AntScout's table
  of published measurements; keeper sources give 7–10 or 8–9 mm; new queens
  are smaller. Head plus mesosoma (above) is 4.4 mm, so about 9 mm total is
  consistent. [sec] (10)
- The queen's gaster, which swells with egg production, is not measured here.
- **Founding sequence**: the dealate queen digs a tunnel into moist soil,
  blocks its entrance, retreats to the bottom and digs a small claustral
  chamber; no depth or diameter was found. [sec] (11)

### Brood

- Keeper sources only: eggs about 0.5 mm; larvae grow from about 1 mm to about
  4 mm over roughly three moults; *L. niger* larvae spin cocoons before
  pupating (no naked pupae). No cocoon length was found. [C] (9)
- Workers are 3–5 mm long [C] (9); note 16 gives about 4 mm.

## What is not known

- Entrance diameter and number for *L. niger*, and whether its colonies open
  extra entrances the way *L. neoniger* does.
- Queen mesosoma width and gaster size from a measured series (length and
  height are in Seifert 1992).
- Any peer-reviewed brood dimensions for *L. niger*, especially cocoon size.

## Implications for the model

1. **An entrance is tunnel-sized, not a funnel.** The evidence points to an
   opening about the width of a gallery (1.5–5 mm), not v1.x's 4–5 cell funnel
   (10–12.5 mm) or the 10 mm proposed in spec 01. A default near 3 mm, swept
   across the gallery range, is defensible; it must also pass the queen
   (head width up to 1.82 mm; mesosoma width unknown).
2. **More than one entrance may be biology, not error.** In *L. neoniger*
   entrances multiply with foraging. If the digging rules can break through to
   the surface, extra entrances should be allowed to emerge and counted, not
   prevented; whether *L. niger* does the same is unknown.
3. **Queen cross-section** is about 1.6 mm (head width) to 1.8 mm (mesosoma
   height) measured, with mesosoma width about 1.9 mm estimated; her gaster is
   unmeasured. A founding shaft or entrance she must pass needs roughly 2 mm or
   more; spec 01's 4 mm shaft clears it. `QUEEN_BODY_R` can default to about
   1 mm with the gaster as a FREE allowance.
4. **Brood item sizes** are free parameters with keeper-level defaults: egg
   0.5 mm, larva 1 → 4 mm with growth, cocoon about worker length; mark them
   [C] and sweep.

## Sources

1. Intra- and intercolony patterns of nest dispersion in the ant *Lasius
   neoniger*: correlations with territoriality and foraging ecology.
   *Oecologia* (1986). https://link.springer.com/article/10.1007/BF00377064
   [sec: search summary; authors not captured; **other species of the genus**]
2. Wang D., McSweeney K., Lowery B., Norman J. M. (1995). Nest structure of ant
   *Lasius neoniger* Emery and its implications to soil modification.
   *Geoderma* 66(3–4):259–272.
   https://www.sciencedirect.com/science/article/abs/pii/001670619400082L
   [sec: abstract as returned by search; as note 11, source 7]
3. Study of ecological characteristics of *Lasius niger* using vegetation data,
   *Zoodiversity*.
   https://ojs.akademperiodyka.org.ua/index.php/Zoodiversity/article/download/502/241
   [sec: search summary]
4. Grześ I. M. and co-authors (2015). Body size of the monomorphic ant *Lasius
   niger*: young colonies along a metal pollution gradient. *Psyche*.
   https://onlinelibrary.wiley.com/doi/10.1155/2015/873415 [sec: search
   summary]
5. A new trait in a well-studied ant: low aggression between workers from
   *Lasius niger* nest complexes. bioRxiv 2024.07.23.604725.
   https://www.biorxiv.org/content/10.1101/2024.07.23.604725v1.full [sec:
   search summary]
6. AntWiki, *Lasius niger*. https://antwiki.org/wiki/Lasius_niger [sec]
7. Seifert B. (1992). A taxonomic revision of the Palaearctic members of the
   ant subgenus *Lasius* s. str. *Abhandlungen und Berichte des
   Naturkundemuseums Görlitz* 66(5).
   http://www.antvid.org/PDF/2561_text.pdf (same scan also at
   https://bwars.com/sites/default/files/diary_downloads/2561_Seifert%20Lasius%201992.pdf)
   [full: species account 6.19 and methods read from the OCR text layer]
8. *Zoosystema* 22(3) (2000), on variation of mesosomal width in *Lasius* and
   *Formica* queens. https://zenodo.org/records/5392741/files/source.pdf?download=1
   [sec: search summary]
9. Keeper and care-sheet sources: https://www.antnest.co.uk/life-cycle/ ;
   https://en.wikipedia.org/wiki/Black_garden_ant [C]
10. AntScout, *Lasius niger* measurement table (published body lengths).
    https://antscout.com/species/lasius-niger [sec]
11. Founding sequence: https://www.ant-shack.com/blogs/ant-articles/lasius-niger-black-garden-ant
    [sec, keeper source]
