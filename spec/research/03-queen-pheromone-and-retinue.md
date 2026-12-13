# 03 — Queen location, queen pheromone and the retinue

Researched 2026-12-13. **[full]** = full text read this session, **[abs]** =
abstract or repository record, **[sec]** = known only through another paper or
a search summary.

## Question

How do workers find and attend the queen? What does the *Lasius niger* queen
pheromone 3-methylhentriacontane (3-MeC31) do, what is its range, do workers
orient to it, and is there a measured cost of producing it? (v1.x charges the
queen a constant fecundity tax for a signal nothing reads.)

## What is established

- 3-MeC31 is the first identified sterility-regulating ant queen pheromone. It
  is a cuticular hydrocarbon, the most abundant single compound on the *L.
  niger* queen and the most abundant hydrocarbon on queen-laid eggs: about 6×
  the worker proportion on queens and about 9× on eggs. [E] (1)
- Function 1 (primer): workers exposed to synthetic 3-MeC31 on glass model
  queens (10 µl of 0.01 µg/µl, renewed every 12 h for 37 days) had less
  activated ovaries than controls (n = 478); plain C31 had no effect. [E] (1)
- Function 2 (releaser): workers attacked 3-MeC31-coated glass dummies less
  than C31 or solvent dummies. It reduces aggression; the paper reports **no
  attraction or orientation experiment**. [E] (1)
- Worker antennae detect it (electroantennogram response above solvent,
  p = 0.043, n = 25). [E] (1)
- Volatility: the authors state 3-MeC31 "has very low volatility" and suggest
  workers meet it mainly by contact — with the queen, and with her eggs, which
  they propose as the vehicle that distributes the signal through the nest
  (cocoons and nest soil are mentioned as further possible routes; none of
  this was tested). [E] for low volatility; [?] for the distribution route (1)(2)
- It is an honest indicator: it correlates with queen maturity and fecundity,
  and workers are more likely to kill surplus queens that carry little of it.
  [E] (2)
- An immune challenge (LPS) cut 3-MeC31's share of the queen's profile by 21%
  (p = 0.007) while the other 29 peaks did not change. [E] (1)
- The pheromone also has "a weak negative effect on queen productivity and
  oogenesis": queens appear to be slightly inhibited by their own signal,
  which is on them and on their brood — a possible negative feedback matching
  egg-laying to the amount of brood already present. [E] (3)
- Across three *Lasius* species only 3-MeC31 among four 3-methylalkanes clearly
  inhibited worker fecundity; 3-methylalkanes are physiologically and
  genetically coupled to fecundity in at least one species and evolve slowly.
  Both enantiomers suppress worker ovaries. [E] (4)(5)
- General (other ants): attraction to the queen is a recognised function of
  ant queen pheromones, queen attractiveness transfers in extracts, and retinue
  workers lick and groom the queen; identified retinue/attraction compounds
  include neocembrene in pharaoh ants, and queen cuticular volatiles plus
  hydrocarbons in *Oecophylla smaragdina*. [E] for those species (6, [sec])
- *Camponotus fellah*: the queen's chamber floor carries its own heavy-
  hydrocarbon signature, distinct from the queen's own cuticle extract. [E]
  other species (7)

## What is not known or contested

- **Whether *L. niger* workers orient to the queen, and by what cue: nothing
  found.** No retinue study, no attraction assay and no measurement of an
  attraction distance for *L. niger* turned up. The only behavioural responses
  measured to 3-MeC31 are less aggression and less ovary activation.
- **Is there a cost? Contested, and never measured as a fecundity cost.**
  - Holman et al. (2010) read the immune-challenge result as implying that
    3-MeC31 "is physiologically costly relative to other cuticular
    hydrocarbons" (handicap), while stating the alternative that production
    simply tracks reproductive physiology (index) could not be excluded. (1)
  - Holman's 2010 review: "almost all data on putative queen pheromones appear
    to be equally consistent with the handicap and index hypotheses." (2)
  - Holman (2012, *Evolution*) says several lines of evidence suggest the
    realised cost "may be non-trivial", and that juvenile hormone had opposing,
    dose-dependent effects on pheromone production and fecundity (and was
    lethal at high dose) — i.e. an endocrine *constraint* linking the two,
    rather than a measured energy or egg price. I read only the abstract. (8)
  - No source found puts a number on the cost, and none shows it as a constant
    tax on egg-laying. The nearest thing to a "fecundity effect of the
    pheromone" is the self-inhibition in (3), which is a response to the signal,
    not a cost of making it.
- Whether eggs really carry the signal around the nest (and so whether
  "queenlessness" is sensed as a lack of fresh eggs) is a hypothesis in (1)(2).
- Whether an airborne component exists at all for *L. niger*: not found.

## Implications for the model

1. **Remove the constant fecundity tax.** Nothing found supports a fixed
   per-day egg cost of signalling. If a cost is kept it is [FREE] and must be
   labelled so; the evidence supports at most "signal output falls when the
   queen is in poor condition" (1), which is a readout of her state, not a
   charge against it.
2. **The queen signal is a contact mark, not a field workers climb.** A
   long-range diffusing "queen pheromone gradient" would be invention for this
   species: 3-MeC31 is of very low volatility. The honest local rule is:
   a worker who touches the queen, or touches an egg, registers "queen signal
   present" (and its strength). That contact can reset a per-worker
   queen-contact timer that decays — the worker's own memory, not a global.
3. **How workers end up around the queen** then has to come from things that
   are evidenced: (a) she sits where brood-tenders aggregate (note 02, note
   04), because she lays the eggs there; (b) reduced aggression/arrestment on
   contact — a worker who touches her is less likely to leave, which is the
   same leave-probability mechanism as cluster formation; (c) by analogy with
   *C. fellah*, the substrate around her becomes distinctly marked. A retinue
   then is an arrestment zone of radius ~contact, not a homing target.
   Attraction over more than antennal range must be declared [FREE] and
   justified by other-species evidence only (6).
4. **Eggs as signal carriers** gives a cheap, local queenright test: fresh eggs
   in reach = queen recently alive. This is a hypothesis in the literature (1),
   so mark it [?], but it needs no global and replaces "every worker knows
   where the queen is" for orphan detection.
5. **Queen self-regulation by brood contact** (3) supports the plan's existing
   direction "she counts brood within her own reach": the signal on her own
   brood weakly depresses her laying. The effect size is described as weak.

Free parameters [FREE]: contact-timer decay, arrestment probability at the
queen, any signal-strength-to-condition mapping, any diffusion radius if one is
adopted against the evidence.

## Sources

1. Holman L, Jørgensen CG, Nielsen J, d'Ettorre P (2010). Identification of an
   ant queen pheromone regulating worker sterility. *Proc R Soc B*
   277(1701):3793–3800. https://pmc.ncbi.nlm.nih.gov/articles/PMC2992706 [full]
2. Holman L (2010). Queen pheromones: the chemical crown governing insect
   social life. *Commun Integr Biol* 3(6):558–560.
   https://pmc.ncbi.nlm.nih.gov/articles/PMC3038062 [full]
3. Holman L, Leroy C, Jørgensen C, Nielsen J, d'Ettorre P (2013). Are queen ants
   inhibited by their own pheromone? Regulation of productivity via negative
   feedback. *Behav Ecol* 24(2):380–385.
   https://agris.fao.org/search/en/records/65de3a467c7033e84bea228f [abs]
4. Holman L, Lanfear R, d'Ettorre P (2013). The evolution of queen pheromones
   in the ant genus *Lasius*. *J Evol Biol* 26(7):1549–1558.
   https://datadryad.org/dataset/doi:10.5061/dryad.802t8 ;
   https://robertlanfear.com/publications/assets/Holman_etal_JEB_2013.pdf [abs via search records]
5. Motais de Narbonne et al. (2016). Biological activity of the enantiomers of
   3-methylhentriacontane, a queen pheromone of the ant *Lasius niger*. *J Exp
   Biol* 219(11):1632.
   https://cob.silverchair.com/jeb/article-pdf/219/11/1632/1891242/jeb136069.pdf [abs via search record]
6. Zeng H (2023). Functional properties of ant queen pheromones as revealed by
   behavioral experiments. *Behav Ecol Sociobiol* 77:113.
   https://link.springer.com/article/10.1007/s00265-023-03378-8 [sec — abstract
   and search excerpts only; the pharaoh-ant, *Oecophylla* and retinue-licking
   statements are as given in search summaries of this and neighbouring
   records, **other species**]
7. Heyman Y, Shental N, Brandis A, Hefetz A, Feinerman O (2017). Ants regulate
   colony spatial organization using multiple chemical road-signs. *Nat Commun*
   8:15414. https://pmc.ncbi.nlm.nih.gov/articles/PMC5461491 [full; **Camponotus fellah**]
8. Holman L (2012). Costs and constraints conspire to produce honest signaling:
   insights from an ant queen pheromone. *Evolution* 66(7):2094–2105.
   https://datadryad.org/dataset/doi:10.5061/dryad.222q601n [abs]
