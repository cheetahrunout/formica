# 17 — Existing models of ant nest excavation and construction

Researched 2026-12-13. Access level is stated per source: **[full]** = full text
read this session, **[abs]** = abstract or repository record read, **[sec]** =
known only through what another paper or a search summary says about it.

## Question

What 3D (or other) agent-based models of ant nest excavation already exist,
what rules did they use, and what did they reproduce? This is to learn from,
and to know what has already been shown.

## What is established

**No published agent-based model was found that excavates a 3D soil volume
with individual ants and produces chambers and tunnels.** The existing models
fall into five groups, none of which is that.

### 1. 3D, individual-based, but construction not excavation: Khuong et al. 2016 (*Lasius niger*)

- Lattice of 200 × 200 × 200 cells of 0.5 mm, time step 1 s, 500 ants. Each ant
  occupies one cell and perceives its 26 neighbours. Random walk in six
  directions, restricted to cells in contact with built material; ants cannot
  enter occupied cells. [E] (1)
- Rules: an unladen ant picks up with probability depending only on the number
  n of material cells among its 26 neighbours (rate 0.029 s⁻¹ per pellet); a
  laden ant drops with rate 0.025 s⁻¹ spontaneously plus 0.11 s⁻¹ per
  neighbouring pellet; the drop rate is multiplied by a height template taken
  from the measured distribution of deposition heights (minimum 4.02 ± 0.33 mm,
  maximum 8.46 ± 0.64 mm, against a body length of 4.1 ± 0.14 mm) and by
  `exp(−τ·η_m)`, where τ is the time since the last deposit in the
  neighbourhood. Each deposited particle is time-stamped; that stamp is the
  pheromone. Diffusion is neglected. [E] (1)
- All rates were measured on individual ants; the **only free parameter is the
  pheromone lifetime**. Without the pheromone no structure forms. With a
  lifetime of 800 to 1,200 s the model reproduces pillar density (about
  0.3 per cm²), spacing (about 10 mm), roof growth and merging into arches,
  and remodelling. At longer lifetimes it over-predicts merging; at 1,000 h
  nothing forms. [E] (1)
- Scope: above-ground deposition on a 2 to 3 mm layer too thin to dig in. The
  paper states that digging is a different behaviour and does not model it.
  [E] (1)

### 2. Individual-based excavation, but 2D: Toffin et al. 2009 (*Lasius niger*)

- Lattice of 600 × 600 cells of 0.07 mm², time step 1 min, 5,400 steps, initial
  round cavity. A cell can be dug only if one of its eight neighbours is
  already dug and an ant can reach it. Dig probability depends on a pheromone
  in neighbouring cells (each dug cell is loaded with 100 units, evaporation
  0.05 per step, half-response at 50 units, spontaneous probability 0.1%).
  Crowding is represented through the perimeter, P ≈ A^0.5. [E] (2)
- Reproduced: the round-to-branched transition and its exponents (before 0.53
  to 0.59; after 1.66 to 3.17), but **only with a non-linear response**; the
  linear version gave no transition. [E] (2)
- The pheromone on dug faces is a modelling assumption; it was not measured.
  [E] (2)

### 3. Excavation models without individuals

- **Buhl et al. 2005 (*Messor sancta*).** Rules for individual digging and
  recruitment produce logistic excavation and a near stop "despite the absence
  of any explicit negative feedback", and a linear relation of volume to group
  size. Volume dynamics only, no geometry. Other genus. [E] (3, abstract as
  returned by search)
- **Gautrais et al. 2014 (*Messor sancta*).** A 2D network-growth model with no
  individual ants: a workforce that inactivates at a constant rate is shared
  among active tunnel fronts; new fronts start at a constant rate from the
  edge, from tunnel walls at roughly right angles, or from nodes; tunnels have
  constant width; collisions make nodes. Reproduced total length, node and edge
  counts, degree, and the increase of meshedness with group size (for example
  0.0, 0.09, 0.19), with a predicted plateau above about 2,000 workers in an
  unbounded space. Stopping is by inactivation, which the authors say stands
  in for lack of space. Other genus. [E] (4)
- **Rasse and Deneubourg 2001 (*L. niger*); Rajendran et al. (*Camponotus
  fellah*).** The first describes digging as self-limiting, with final volume
  and rate almost proportional to group size; whether it contains a formal
  model could not be checked. The second has a model with age-dependent
  digging, fitted to fixed-demography experiments, in which volume saturates
  in proportion to the population. [E] (5)(6, both from abstracts or
  summaries)

### 4. Cellular automata of traffic at the digging face (fire ants; other genus)

- **Avinery et al. 2023.** One-dimensional tunnels of cells one body length
  long holding at most two ants. Ants enter from a reservoir with an
  individual probability, walk to the face, remove a pellet per time step up
  to a carrying capacity, and return; an ant that finds the next cell full
  reverses without a load. Ants do not communicate; each estimates its own
  collision frequency, and "agitation" makes an ant less likely to rest when
  collisions are frequent. Four free parameters (number of tunnels, work–rest
  constant, relaxation length, steady participation). Reproduced the three
  stages of excavation rate (constant, fast decay, t^(−1/2)); a scaling
  argument with no interactions gives the last stage. Measured walking speed
  in tunnels 0.27 ± 0.09 body lengths per second. [E] (7)
- **Aguilar et al. 2018.** A similar automaton shows that unequal workload and
  turning back at a cluster minimise clogging; removing the five most active
  of 30 ants did not reduce output. [E] (8, summary as returned by search)

### 5. Mechanics, and 3D termite construction

- **Buarque de Macedo et al. 2021 (*Pogonomyrmex*).** Real-time 3D X-ray CT
  plus a discrete-element reconstruction of every grain. Forces relax around
  tunnels because arches form, so the grains an ant takes from the tunnel
  surface are under low stress; ants dig piecewise linearly downward. A model
  of the soil, not of the ants. [E] (9, abstract)
- **Ladley and Bullock; Hill and Bullock (termites).** 3D agent-based models of
  *building* with pheromone diffusion, movement constraints and structural
  integrity; a later version adds trail pheromone and gets narrower pillars
  with lateral extensions. Construction, not excavation; other order. [E]
  (10, search summary)
- A 2006 conference abstract describes an individual-based model of tunnel
  excavation in the termite *Coptotermes formosanus*, built from experimental
  rules, in which tunnel orientation comes from dead reckoning and responses
  to wall relief, deliberately without pheromone gradients. [?] (11, search
  summary of an abstract)
- A review of nest growth and form in ants and termites (Perna and Theraulaz
  2017) covers both digging and building; it could not be opened. [sec] (12)

## What is not known or contested

- Whether any 3D individual-based excavation model exists that was missed.
  The searches used the obvious terms and returned none; a 2025 review in
  *Insectes Sociaux* that "incorporates newer approaches, including
  robophysics" was mentioned in results and not read. Absence here is absence
  from this search, not proof.
- No model found has backfilling, a population that changes while digging,
  brood, or a colony living in the nest it digs. Every model stops at a nest
  that is dug once by a fixed group.
- No model found derives its dig-site rule from something an ant is known to
  sense. Toffin's face pheromone is assumed; Avinery's collision counting is
  plausible and unmeasured for *Lasius*.
- The pheromone lifetime in (1) is for a building pheromone on deposited
  pellets. Whether the same mark exists on excavated faces or spoil is
  unsourced.
- No model found includes gravity, moisture or temperature in the choice of
  where to dig.

## Implications for the model

- **Formica 2's excavation would be new in three ways**: 3D individual-based
  digging; digging by a colony that lives, grows and shrinks in the result;
  and backfill. That is a reason for care, not confidence: there is no prior
  model to check the 3D result against, only the measurements in notes 11 to
  13.
- What has already been shown, and should be reproduced as regression tests
  rather than claimed as findings:
  1. Volume saturates in proportion to group size with no explicit stop (3)(5).
  2. A round cavity breaks into branches only if the response to the local
     stimulus is non-linear (2). This gives a sharp control: make the response
     linear and the transition must vanish.
  3. Long-time excavation rate decays as t^(−1/2) from travel distance alone
     (7). A decaying rate is therefore not evidence of regulation; the control
     is a non-interacting run.
  4. Meshedness rises with group size (4).
- Lessons for rule design:
  - Khuong et al. is the template for method: every rate measured on
    individuals, one free parameter, swept, and the sweep reported including
    where the model fails. The project's rule that invented constants are free
    parameters is the same discipline.
  - Their perception is the 26-cell neighbourhood, which is exactly a voxel
    model's "substrate within reach". Dig and drop probabilities that depend
    on the count of solid or loose neighbours are local in the project's
    sense.
  - Time-stamping material at the moment it is moved is a cheap, local way to
    carry "recently worked here" without a diffusing field. The plan's
    per-voxel dig-age field is the same idea.
  - In the fire-ant automata the regulating signal is contact rate, and the
    regulating act is turning back. The project already senses crowding; using
    the same sense for traffic and for digging keeps one definition.
- Scale warning: the models that reproduce real structure use cells of 0.26 mm
  (2) and 0.5 mm (1), smaller than an ant. Formica 2 uses 10 mm, larger than
  the ant and larger than the tunnel. None of these models shows that the
  phenomena survive at that resolution. The slab at thickness 1 is the place
  to find out, by running the Toffin experiment in it.

### Candidate validation targets

| Quantity | Target | Source |
|---|---|---|
| Shape exponent before and after transition, slab | about 0.5, then 1.5 to 1.8 | *L. niger* experiment (2) |
| Linear-response control | No transition | model result (2) |
| Non-interacting control | Late excavation rate about t^(−1/2) | (7); other genus |
| Meshedness against group size | Increasing | (4); other genus, 2D |
| Volume against group size | Proportional, without a volume term | (3)(5) |

Invention that must be declared free: any dig-mark lifetime (the measured 800
to 1,200 s is for a building pheromone and was itself a fitted value); the
non-linearity of the crowding response; work–rest parameters.

## Sources

1. Khuong A., Gautrais J., Perna A., Sbaï C., Combe M., Kuntz P., Jost C.,
   Theraulaz G. (2016). Stigmergic construction and topochemical information
   shape ant nest architecture. *PNAS* 113(5): 1303–1308. **[full]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC4747701
2. Toffin E., Di Paolo D., Campo A., Detrain C., Deneubourg J.-L. (2009). Shape
   transition during nest digging in ants. *PNAS* 106(44): 18616–18620.
   **[full]** https://pmc.ncbi.nlm.nih.gov/articles/PMC2773997
3. Buhl J., Deneubourg J.-L., Grimal A., Theraulaz G. (2005). Self-organized
   digging activity in ant colonies. *Behavioral Ecology and Sociobiology* 58:
   9–17. **[sec]** https://link.springer.com/article/10.1007/s00265-004-0906-2
4. Gautrais J., Buhl C., Valverde S., Kuntz P., Theraulaz G. (2014). The role
   of colony size on tunnel branching morphogenesis in ant nests. *PLoS ONE*
   9(10): e109436. **[full, first 100,000 characters; parameter values are in
   images and were not read]** https://pmc.ncbi.nlm.nih.gov/articles/PMC4198125
5. Rasse P., Deneubourg J.-L. (2001). Dynamics of nest excavation and nest size
   regulation of *Lasius niger*. *Journal of Insect Behavior* 14: 433–449.
   **[sec]** https://doi.org/10.1023/A:1011163804217
6. Rajendran H., Weinberger R., Fonio E., Feinerman O. Colony demographics
   shape nest construction in *Camponotus fellah* ants. *eLife* 100706.
   **[sec]** https://elifesciences.org/articles/100706
7. Avinery R., Aina K. O., Dyson C. J., Kuan H.-S., Betterton M. D., Goodisman
   M. A. D., Goldman D. I. (2023). Agitated ants: regulation and
   self-organization of incipient nest excavation via collisional cues. *J. R.
   Soc. Interface* 20: 20220597. **[full]**
   https://crablab.gatech.edu/pages/publications/pdf/ram_interface_2023.pdf
8. Aguilar J. and co-authors (2018). Collective clog control: optimizing
   traffic flow in confined biological and robophysical excavation. *Science*
   361: 672. **[sec]**
   https://crablab.gatech.edu/pages/publications/pdf/science-2018.pdf
9. Buarque de Macedo R., Andò E., Joy S., Viggiani G., Pal R. K., Parker J.,
   Andrade J. E. (2021). Unearthing real-time 3D ant tunneling mechanics.
   *PNAS* 118(36): e2102267118. **[abs]**
   https://authors.library.caltech.edu/records/nm7th-hgm94
10. Ladley and Bullock, The role of logistic constraints in termite
    construction of chambers and tunnels (journal not confirmed; the file name
    suggests *J. Theor. Biol.*); Hill and Bullock, ECAL 2015. **[sec]**
    https://eprints.soton.ac.uk/261442/1/ladley_bullock_jtb.pdf and
    https://eprints.soton.ac.uk/376660/1/Hill_20and_20Bullock_20ECAL_202015.pdf
11. Entomological Society of America 2006 meeting abstract on an
    individual-based model of *Coptotermes formosanus* tunnelling. **[sec]**
    https://esa.confex.com/esa/2006/techprogram/paper_25670.htm
12. Perna A., Theraulaz G. (2017). When social behaviour is moulded in clay: on
    growth and form of social insect nests. *Journal of Experimental Biology*
    220: 83–91. **[sec]**
    https://cob.silverchair.com/jeb/article/220/1/83/33438/When-social-behaviour-is-moulded-in-clay-on-growth
