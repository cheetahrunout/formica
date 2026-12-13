# 15 — Soil temperature with depth, and the physics of spoil

Researched 2026-12-13. Access level is stated per source: **[full]** = full text
read this session, **[abs]** = abstract or repository record read, **[sec]** =
known only through what another paper or a search summary says about it.
"Our arithmetic" marks a number computed here from figures a source gives.

## Question

What is a realistic soil temperature against depth and season in temperate
soil (damping depth, phase lag), given that v1.x and the v2.0 plan use a fixed
surface-warmth term decaying with depth and no seasonal damping? What is the
angle of repose of loose excavated pellets, and what shape are ant mounds?

## What is established

### Soil temperature

- For a sinusoidal surface temperature over a uniform soil, the standard
  conduction solution is

  `T(z,t) = T_avg + A0 · exp(−z/d) · sin(ωt + φ − z/d)`

  with `d = sqrt(2α/ω) = sqrt(α · period / π)` the damping depth, α the thermal
  diffusivity and ω the angular frequency. The amplitude falls by 1/e per
  damping depth, and the wave is delayed by `z/d` radians, i.e. by
  `(z2 − z1) / sqrt(4πα/period)` in time between two depths. Assumptions: the
  surface has been oscillating as a sine; the mean is the same at all depths;
  uniform soil; no convection, freezing or thawing. [E] (1)
- Worked example in the same text: α = 0.50 × 10⁻⁶ m² s⁻¹ gives a **daily
  damping depth of 11.7 cm** and an **annual damping depth of 224 cm**; the
  annual wave penetrates √365 ≈ 19.1 times deeper than the daily one. [E] (1)
- Measured diffusivity in a field profile in Spain: 0.4 to 0.8 × 10⁻⁶ m² s⁻¹ in
  the upper soil, 1 to 1.3 × 10⁻⁶ m² s⁻¹ deeper. [E] (2, search summary of a
  preprint; not read)
- **Measured annual range, temperate grassland:** a meadow on silt loam in
  south-western Wisconsin (43°50′ N), one year: annual soil temperature range
  30 °C at 15 cm and 17 °C at 120 cm; lowest soil temperature −7 °C; the wave at
  all depths followed the air temperature wave. [E] (3)
  - From those two ranges the annual damping depth is about 185 cm
    (105 cm / ln(30/17); our arithmetic), close to the textbook 224 cm.
- Consequences over the v2 soil column (our arithmetic from the formula, with
  d between 1.85 and 2.24 m):

  | Depth | Annual amplitude, fraction of surface | Lag behind surface |
  |---|---|---|
  | 0.1 m | 0.95 to 0.96 | 3 days |
  | 0.3 m | 0.85 to 0.87 | 8 to 9 days |
  | 0.5 m | 0.76 to 0.80 | 13 to 16 days |
  | 1.0 m | 0.58 to 0.64 | 26 to 31 days |
  | 2.0 m | 0.34 to 0.41 | 52 to 63 days |
  | 2.4 m | 0.27 to 0.34 | 62 to 75 days |

  The daily wave (d ≈ 12 cm) is under 5% of its surface amplitude below about
  35 cm.
- So in winter the soil is **warmer at depth than at the surface**, and in
  summer cooler; the gradient reverses twice a year, around the times the
  surface crosses the annual mean, with the reversal arriving later at depth.
  This follows directly from the lag term. [E] (1)
- In a laboratory column with a lamp-heated surface, daytime surface means of
  22.2, 35.9 and 47.9 °C became 22.2, 25.5 and 26.2 °C at about 10 cm: most of
  a diurnal surface excess is gone within 10 cm. [E] (4)
- Soil moisture rises and temperature falls with depth in summer, and both
  fluctuate more near the surface. [E] (5, search summary of a review)
- Soil CO₂ rises with the log of depth, by 1,500 to 4,400 ppm per ten-fold
  depth in Florida sand, reaching 0.25 to 0.8% at 175 cm and several percent in
  clay or near a water table. Included because it is the other depth gradient
  an ant could read; the one test available says ants do not use it (note 12).
  [E] (6)

### Spoil and mounds

- Angle of repose of granular materials: dry sand about 34 to 35°; damp sand
  about 40°; wet sand about 45°; generic soil 30 to 45°. Liquid bridges make
  wet granular material cohesive, and the critical angle of a wet pile can
  approach vertical. Values depend on the method of measurement. [E as general
  physics; [?] for ant pellets specifically] (7)
- Fire ant mounds: mound slope measured by 3D scanning ran from about 36° to
  26° depending on sun angle and about 28° at lower temperatures. Other genus,
  and a built and occupied mound, not a spoil heap. [E] (8, search summary)
- ***Lasius niger* mounds are not spoil heaps.** The two field mounds scanned
  were 27 cm high on a 26 cm base and 21 cm high on a 27 cm base, about 30%
  void, built of pillars and roofs from pellets bonded with a pheromone-marked,
  moist sand-clay material. A cone 27 cm high on a 13 cm radius has a side
  slope of about 64° (our arithmetic), well above any angle of repose for
  loose grains: the structure is cohesive and built. [E] (9)
- Lab construction by *L. niger*: pillars reach a density of about 0.3 per cm²
  with nearest-neighbour spacing 9.9 ± 0.7 mm; roofs begin when pillars reach
  about 4 mm, one body length (4.1 ± 0.1 mm). [E] (9)
- **Where an ant drops spoil depends on local slope.** *Pheidole oxyops* dumps
  sand in a crescent about 13 cm from the entrance; tilting the pile by 15°
  moved the mean drop point from 0.53 to 0.46 (downhill tilt) or 0.63 (uphill
  tilt) of the way across the pile. Ants drop near where the slope turns from
  up to down, which stops material rolling back to the entrance. Natural piles
  have a gentle inner slope and a steep, unstable outer slope with small
  repeated landslides; 77.5% of dumped loads rolled, almost all on the outer
  slope. Other genus. [E] (10)
- *Pheidole ambigua* builds a ring of soil 23 to 72 mm wide around its
  entrance, roughly sinusoidal in cross-section. Other genus. [E] (11, search
  summary)
- *Pogonomyrmex badius* spreads sand in a flat disc of 80 to 5,700 cm² (mean
  1,540 cm²); disc area predicts nest volume (R² = 92% on logs). A marked disc
  20 cm across spread to more than 50 cm within a year by weather. Other genus.
  [E] (12)
- *Lasius neoniger* nests are located by "soil craters" around their entrances,
  and the species is counted among the most conspicuous mound builders in North
  American turf. [E] (13, search summary)

## What is not known or contested

- **No measurement of a *Lasius niger* lawn crater** (ring radius, height,
  slope, carry distance from the entrance) was found. The crater is in the
  knowledge base as a description only.
- **No angle of repose for ant-made pellets** of any species was found. Pellets
  are moist aggregates when dropped and dry afterwards; which regime governs
  the pile is unsourced.
- Whether *L. niger* drops spoil by a slope rule like *Pheidole*, by distance,
  or by returning along its own path is unsourced.
- Weathering of spoil (rain, wind) is documented for *Pogonomyrmex* discs only.
- Real soil is not uniform: diffusivity changes with moisture and depth, snow
  insulates the surface in winter, and freezing adds latent heat. The sine
  solution is a first approximation. The plan's rock cap between arena and
  soil has its own diffusivity (rock is higher), which the model would need to
  state.
- The nest itself changes local temperature very little by conduction in what
  was read, but mound-building species do alter it; no number for *Lasius*
  underground nests. Nurses hold brood about 4 °C above ambient in v1.8 (a
  model result recorded in CLAUDE.md, not a field measurement).

## Implications for the model

- **The damped annual wave is three parameters and one closed-form
  expression.** It needs `T_avg`, the surface amplitude and phase that the
  ambient curve already has, and one new parameter, the diffusivity (or the
  damping depth directly). It is analytic, needs no heat solver, and is
  evaluated per ant position exactly as `tempAt()` is now. The plan defers it
  to phase 10 together with real conduction; the evidence suggests splitting
  them: the analytic wave could come in with the 3D nest, and only real
  conduction (nest-modified heat flow) stays deferred.
- Why it matters now and not later: with a fixed warmth term that only decays
  with depth, a 2.4 m column has no winter refuge and no summer refuge. The
  questions phase 6 is meant to answer (depth distribution, where brood sits,
  seasonal migration; notes 11 and 14) have temperature with depth as their
  only sourced driver, in *L. niger* itself (4).
- Keep one thermal scalar: the wave gives temperature at a point; everything
  still multiplies by `thermNow` evaluated at that temperature.
- Dormancy interacts: at 1 m the annual minimum arrives about a month after the
  surface minimum, and at 2 m about two months. A colony that winters deep
  experiences a later and shallower winter than the surface. That is a
  mechanical cost or benefit of depth that needs no scripting. The chilling
  requirement and its timing would have to be re-measured, with the v1.1
  thermal-gate control, because the control reads temperature directly.
- Spoil: a local cellular rule that lets a loose voxel slide when the height
  step to a neighbour exceeds a threshold gives an angle of repose. At 1 cm
  voxels, a one-voxel step per one-voxel run is 45° and one per two is 27°, so
  the representable angles are coarse; a stochastic slide probability gives
  intermediate slopes.
- Drop rule consistent with (10): a laden ant outside drops when the surface
  under her turns from rising to level or falling. This is local (the surface
  normal at her position, which the movement model already carries) and it
  produces a ring at a distance without any ant knowing the distance.
- The plan treats the mound as emergent from dropped spoil settling to an
  angle of repose. That describes a crater or a disc. It does not describe the
  27 cm *L. niger* mound of (9), which is built, cohesive and chambered. The
  spec should say which of the two v2.0 claims to reproduce; the crater is the
  one the settling rule can produce.

### Candidate validation targets

| Quantity | Target | Source |
|---|---|---|
| Annual damping depth | 1.85 to 2.24 m (α ≈ 0.35 to 0.5 × 10⁻⁶ m² s⁻¹) | (1); (3), our arithmetic |
| Annual range at 1.2 m relative to 0.15 m | 17/30 = 0.57 | (3) |
| Daily damping depth | about 12 cm | (1) |
| Lag of annual wave | 26 to 31 days per metre | (1), our arithmetic |
| Loose spoil slope | 34 to 45° depending on moisture | (7): general granular physics, not ant pellets |
| Spoil mass balance | Surface spoil volume equals excavated volume minus volume left below ground (2.5 to 17%, note 13) | conservation, with notes 13 (13)(14) |
| Spoil position | A ring or crescent set back from the entrance, not a heap in the hole | *Pheidole* (10)(11): other genus, shape only |
| Spoil area against nest volume | Monotonic, tight relation (R² = 92% on logs in *P. badius*) | (12): other genus |

Invention that must be declared free: the slide threshold and probability; the
drop rule constants; pellet cohesion and its loss with drying; any weathering
rate; the surface mean and amplitude for the chosen site (these are climate
inputs, to be taken from a named station rather than invented).

## Sources

1. *Rain or Shine: An Introduction to Soil Physical Properties and Processes*,
   section 13.4, Sub-surface soil temperatures. Oklahoma State University
   open textbook; the LibreTexts mirror was read (page dated 2025; its byline
   spells the author "Tyson Oschner", not verified). **[full]**
   https://geo.libretexts.org/Courses/Coalinga_College/Rain_or_Shine%3A_An_Introduction_to_Soil_Physical_Properties_and_Processes_(CRPSCI_036)/13%3A_Soil_Temperature/13.04%3A_Sub-surface_soil_temperatures
   (original: https://open.library.okstate.edu/rainorshine/chapter/13-4-sub-surface-soil-temperatures/)
2. EGUsphere preprint 2023-462 on apparent thermal diffusivity from soil and
   borehole temperature profiles in Spain. **[sec]**
   https://egusphere.copernicus.org/preprints/2023/egusphere-2023-462/egusphere-2023-462.pdf
3. Sartz R. S. (1967). *Annual soil temperature wave at four depths in
   southwestern Wisconsin.* Research Note NC-32, USDA Forest Service, North
   Central Forest Experiment Station. **[abs]**
   https://research.fs.usda.gov/treesearch/11086
4. García Ibarra F. et al. (2024). *J. Anim. Ecol.* 93: 319–332; thesis
   chapter. **[full]**
   https://www.dictionnaire-amoureux-des-fourmis.fr/Noms%20propres/G/Garcia%20Ibara/GARCIA_IBARRA_2024_these.pdf
5. Review statement returned by search alongside Bollazzi, Kronenbitter &
   Roces (2008), *Oecologia*. **[sec]**
   https://link.springer.com/doi/10.1007/s00442-008-1113-z
6. Tschinkel W. R. (2013). Florida harvester ant nest architecture, nest
   relocation and soil carbon dioxide gradients. *PLoS ONE* 8(3): e59911.
   **[full]** https://pmc.ncbi.nlm.nih.gov/articles/PMC3610692
7. "Angle of repose", Wikipedia; a Dartmouth fluid-mechanics text table; and
   reviews of wet granular media, all as returned by search. **[sec]**
   https://en.wikipedia.org/wiki/Angle_of_repose ;
   https://arxiv.org/pdf/cond-mat/0601660.pdf
8. Vogt J. T., Wallet B., Freeland T. B. (2008). Imported fire ant mound shape
   characteristics along a north–south gradient. *Environmental Entomology*
   37: 198–205; and a 3D sampling paper in *Florida Entomologist* 90(3).
   **[sec]**
   https://bioone.org/journals/florida-entomologist/volume-90/issue-3/0015-4040(2007)90[553:TSMFCA]2.0.CO;2/THREE-DIMENSIONAL-SAMPLING-METHOD-FOR-CHARACTERIZING-ANT-MOUNDS/10.1653/0015-4040(2007)90[553:TSMFCA]2.0.CO;2.full
9. Khuong A., Gautrais J., Perna A., Sbaï C., Combe M., Kuntz P., Jost C.,
   Theraulaz G. (2016). Stigmergic construction and topochemical information
   shape ant nest architecture. *PNAS* 113: 1303–1308. **[full]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC4747701
10. Tofilski A., Ratnieks F. L. W. (2008). Simple rules based on pile slope are
    used in the self organization of sand pile formation by *Pheidole oxyops*
    ants. *Insectes Sociaux* 55: 37–42. **[full]**
    https://drawwing.github.io/files/tofilski_ratnieks_2008.pdf
11. Robinson E. J. H., Holcombe M., Ratnieks F. L. W. (2008). The organization
    of soil disposal by ants. *Animal Behaviour*. **[sec]**
    https://eprints.whiterose.ac.uk/46216/1/RobinsonExcavation2008.pdf
12. Tschinkel W. R. (2015). Biomantling and bioturbation by colonies of the
    Florida harvester ant, *Pogonomyrmex badius*. *PLoS ONE* 10(3): e0120407.
    **[full]** https://pmc.ncbi.nlm.nih.gov/articles/PMC4368782
13. Wang D., McSweeney K., Lowery B., Norman J. M. (1995). Nest structure of
    ant *Lasius neoniger* Emery and its implications to soil modification.
    *Geoderma* 66: 259–272; and turf-management sources returned with it.
    **[sec]**
    https://experts.illinois.edu/en/publications/nest-structure-of-ant-lasius-neoniger-emery-and-its-implications-/
