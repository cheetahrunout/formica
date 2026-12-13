# 18 — When a hauler puts her load down, and what ants do about a blocked passage

Researched 2026-12-13, when the owner asked whether a real ant has a "timeout"
for dropping a load, and how ants handle a closed passage. **[full]** = full
text read, **[abs]** = abstract or record, **[sec]** = known only through a
search summary or another paper. Several items are drawn from notes 12, 13, 15
and 17 and are cited there in full.

## Question

1. What makes a laden worker put a soil pellet down? Is there anything like a
   carry-time limit?
2. When a passage is closed (by a fill, a dropped load, settling spoil or a
   collapse), what do real ants do?

## What is established

### Putting a load down

- ***Lasius niger*, measured on individual ants:** a laden ant drops her pellet
  at a spontaneous rate of 0.025 s⁻¹ (a mean carry of about 40 s) plus 0.11 s⁻¹
  per neighbouring pellet; an unladen ant picks up at 0.029 s⁻¹ per pellet. The
  drop rate is further shaped by deposit height and by the freshness of nearby
  deposits (a building pheromone lasting about 800–1,200 s). Measured for
  *construction* on a thin layer, not for excavation. [E] (1, via note 17)
- **There is no carry-time limit in that model, and none was found anywhere.**
  Dropping is a constant per-second chance, raised by nearby material — a
  hazard, not a deadline. A v1.x-style timeout is a crude stand-in for it.
- **Loads are routinely dropped en route inside the nest and carried on by
  others.** Leaf-cutting ants move soil in relays (excavators about 9.5 cm,
  short-distance carriers about 9 cm, long-distance carriers about 168 cm);
  a pellet took about 35 min and 7 workers to leave a new excavation. In
  *Pogonomyrmex badius* pellets at the face are single-coloured but carry a
  mean of 4.4 colours at the surface: sand is dropped and re-formed repeatedly
  on the way up. Other genera. [E] (2, 3, via note 12)
- **Drops inside become backfill.** 2.5% (*P. badius*) to 17%
  (*Trachymyrmex septentrionalis*) of excavated sand stays below ground, as
  chamber backfill, floor linings and filled shafts. *L. niger* in formicaria
  relocates material "in both vertical directions". [E] (3, 4, 5, via note 13)
- **Outside, where an ant drops depends on slope.** *Pheidole oxyops* drops
  near where the surface turns from rising to falling, which builds a crescent
  at a distance without any ant knowing the distance. Other genus. [E] (6, via
  note 15)

### A blocked passage

- **Ants dig blockages out.** In a 1969 study returning foragers began pulling
  out a cotton plug blocking an artificial nest's entrance immediately, even
  with the entrance rotated 180°; older reports describe ants digging through
  sand or clay toward trapped nestmates. Species not captured. [sec] (7)
- ***Camponotus fellah*:** after an induced collapse, workers of all ages dig
  until the lost volume is restored. Other genus. [sec] (8, via note 13)
- ***Aphaenogaster barbigula*** re-excavates its nest chambers after rainfall.
  Other genus. [sec] (9)
- **Closing a passage is also normal behaviour.** The founding *L. niger* queen
  seals the nest after tunnelling, and the first workers remove the seal
  before foraging [sec] (10). *Temnothorax* colonies build walls of sand and
  soil at artificial nest entrances. Other genus. [sec] (11)
- **At a crowded face, ants turn back instead of forcing through.** Fire ants
  avoid clogs because most workers are idle and a descending ant that meets a
  cluster turns back without a load. Other genus. [E] (12, via notes 12 and 16)

## What is not known

- Whether *L. niger* uses the same drop rates when hauling excavated soil
  underground as when building (1). The rates are the only measured *Lasius*
  numbers and are the natural default, but are an extrapolation from building.
- What triggers digging at an obstruction, as opposed to digging from
  crowding. The plug and trapped-nestmate reports (7) show it happens; none
  gives a rule.
- Whether *L. niger* deliberately narrows or plugs entrances, by night or in
  cold weather. Keeper reports exist; no study was found in this session.

## Implications for the model

1. **No timeout.** A laden ant drops with a per-second hazard: a spontaneous
   rate plus a term per pellet she touches, defaulting to the *L. niger*
   measurement (0.025 s⁻¹ and 0.11 s⁻¹, converted to motion-seconds under the
   chosen time compression). Outside, the slope-crest rule decides where the
   spoil pile forms. Drops inside are backfill or relay, picked up again by
   others. This replaces both the v1.x carry timeout and the state-6 trap: a
   hauler can never hold a load for 259 sim-days (see D31 in
   `spec/OPEN-DECISIONS.md`).
2. **A closed passage is not an error state.** Real ants make and remove
   closures. The defensible rule is that an ant whose way is blocked by loose
   spoil or fill digs through it (loose material is easier to dig than
   undisturbed soil), rather than the geometry forbidding the closure. A guard
   that forbids every narrowing would also forbid the founding seal and
   entrance walls that real colonies build.
3. **What still needs a guard** is an engine invariant, not biology: no ant or
   item may be left inside solid material, and the logs should report how often
   and for how long passages stay closed, so a model that seals itself in is
   visible rather than silent.

Free parameters [FREE]: the obstruction-digging trigger; how fast loose spoil
is dug relative to soil; whether drop rates differ underground.

## Sources

1. Khuong A., Gautrais J., Perna A., Sbaï C., Combe M., Kuntz P., Jost C.,
   Theraulaz G. (2016). Stigmergic construction and topochemical information
   shape ant nest architecture. *PNAS* 113(5):1303–1308.
   https://pmc.ncbi.nlm.nih.gov/articles/PMC4747701 [full, via note 17;
   ***Lasius niger***]
2. Pielström S., Roces F. (2013). Sequential soil transport and its influence
   on the spatial organisation of collective digging in leaf-cutting ants.
   *PLoS ONE* 8(2):e57040. https://pmc.ncbi.nlm.nih.gov/articles/PMC3574050
   [full, via note 12; **other genus**]
3. Tschinkel W. R., Rink W. J., Kwapich C. L. (2015). Sequential subterranean
   transport of excavated sand and foraged seeds in nests of the harvester ant,
   *Pogonomyrmex badius*. *PLoS ONE* 10(10):e0139922.
   https://pmc.ncbi.nlm.nih.gov/articles/PMC4624972 [full, via note 13;
   **other genus**]
4. Tschinkel W. R., Seal J. N. (2016). Bioturbation by the fungus-gardening
   ant, *Trachymyrmex septentrionalis*. *PLoS ONE* 11(7):e0158920.
   https://pmc.ncbi.nlm.nih.gov/articles/PMC4938500 [full, via note 13;
   **other genus**]
5. Tůma J., Frouz J. (2015). Nest building activity and bioturbation of the ant
   *Lasius niger* (L.). EGU2015-14899.
   https://meetingorganizer.copernicus.org/EGU2015/EGU2015-14899.pdf
   [full abstract, via note 13]
6. Tofilski A., Ratnieks F. L. W. (2008). Simple rules based on pile slope are
   used in the self organization of sand pile formation by *Pheidole oxyops*
   ants. *Insectes Sociaux* 55:37–42.
   https://drawwing.github.io/files/tofilski_ratnieks_2008.pdf [full, via
   note 15; **other genus**]
7. A 1969 study of plug removal by returning foragers, reached via
   https://dx.doi.org/10.1155/1969/58428 (authors and species not captured).
   [sec]
8. Rajendran H., Weinberger R., Fonio E., Feinerman O. Colony demographics
   shape nest construction in *Camponotus fellah* ants. *eLife* 100706.
   https://elifesciences.org/articles/100706 [sec, via note 13: search
   summary and editors' assessment only; **other genus**]
9. *Aphaenogaster barbigula* re-excavation after rainfall, *Soil Research*
   (1998). https://publish.csiro.au/sr/S98029 [sec; **other genus**]
10. Founding seal removed by first workers, *L. niger*.
    https://en.wikipedia.org/wiki/Lasius_niger [sec]
11. *Temnothorax* entrance walls in artificial nests, *Insects* 12:912 (2021).
    https://pmc.ncbi.nlm.nih.gov/articles/PMC8537756 [sec, figure record only;
    **other genus**]
12. Aguilar J. et al. (2018). Collective clog control: optimizing traffic flow
    in confined biological and robophysical excavation. *Science* 361:672–677.
    [via notes 12 and 16; **other genus**]
