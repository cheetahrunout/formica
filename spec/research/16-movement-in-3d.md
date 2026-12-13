# 16 — How ants walk in 3D structures

Researched 2026-12-13. Access level is stated per source: **[full]** = full text
read this session, **[abs]** = abstract or repository record read, **[sec]** =
known only through what another paper or a search summary says about it.
"Our arithmetic" marks a number computed here from figures a source gives.

Brief by request.

## Question

Do ants prefer floor, wall or ceiling? How does gravity affect movement and
trail following in vertical tunnels? How does traffic work in narrow tunnels?

## What is established

- ***Lasius niger* on inclines** (0.5 m canvas at five tilts up to 60°, 345
  ants): speed falls with slope, about three times slower on the steepest
  incline than on the flat; **walking uphill or downhill makes no measurable
  difference to speed**; ants align increasingly with the line of steepest
  slope as the incline grows, so they spread more up and down than across;
  when they turn they prefer a new uphill or downhill heading, with a slight
  preference for downhill. The authors exclude a direct mechanical effect and
  attribute this to decisions guided by graviception. [E] (1)
- ***L. niger* on a sloped Y-bridge** (branches 15 cm long rising or falling
  10 cm; about 34°, our arithmetic): crossing time 8.1 to 8.8 s with no effect
  of direction; **U-turn rate 3 to 10% on the ascending branch against 41 to
  46% on the descending branch**; the colony chose the upper food source in
  13 of 14 trials and re-allocated to it when it was added later (8 of 9
  colonies that had first chosen the lower one). The choice came from U-turn
  rates, not speed or pheromone; pheromone deposition on slopes was not
  measured. [E] (2)
- ***Solenopsis invicta* in vertical tunnels** (other genus): ants build
  tunnels 1.06 ± 0.23 body lengths wide and climb in them at 2 to 7 body
  lengths per second, some over 9; tunnel diameter has little effect on speed
  over a threefold range but changes posture; slips are arrested within
  82 ± 21 ms, with the antennae contacting the wall first in 92% of head-first
  arrests; the probability of arresting a fall drops below 50% above 1.31 body
  lengths and below 5% at 50% wider than that. The authors propose that
  tunnels are sized so that the walls catch a slipping ant. [E] (3)
- **Traffic in narrow tunnels**, fire ants in glass tunnels of 2, 3, 4 and
  6 mm: regions of fast and slow traffic at every diameter; slowdowns come
  from physical obstruction (ants cannot pass through one another) and from
  brief pauses for antennal contact. Other genus. [E] (4, abstract as
  returned by search)
- At a digging face, fire ants avoid clogs because most ants are idle and a
  descending ant that meets a cluster turns back without a load; in a
  cellular-automaton tunnel a cell holds two ants, and an ant reverses when
  the next cell is full. Other genus. [E] (5)(6)
- *Lasius flavus* tunnels of about 2 mm permit two-way traffic for workers
  with head widths of 0.5 to 1.0 mm. [E] (7)
- In *L. niger* formicaria the width of one-way tunnels correlated with the
  maximum spread of the antennae. [E] (8)
- Large pellets disturb climbing in fire ants (slips and missteps) and are
  argued to hinder antennal contact with walls; this is offered as the reason
  pellets stay small. Other genus. [E] (9)
- In the *L. niger* construction model, ants were restricted to moving in
  contact with built surfaces; measured surface exploration was 87 mm² s⁻¹.
  [E] (10)

## What is not known or contested

- **No study was found on a preference for floor, wall or ceiling** in
  *L. niger* or any other ant inside a nest.
- **No study was found of trail-pheromone following in vertical tunnels**, or
  of whether pheromone is deposited on walls and ceilings. The Y-bridge study
  explicitly did not measure deposition on the slopes.
- The U-turn asymmetry in (2) was measured on bridges outside the nest, in a
  foraging context. Whether an ant inside a nest turns back more often when
  heading down is unsourced. If it did, it would bias traffic upward, which is
  the wrong way for a nest that is supposed to be occupied at depth; the
  authors relate it to foraging up plants for honeydew.
- Speed against slope: a threefold slowing at 60° on canvas (1), but none at
  about 34° on a bridge (2), and none between horizontal and vertical in fire
  ant tunnels where the walls are within reach (3). Whether *L. niger* slows
  in a vertical tunnel it can brace against is unsourced. [?]
- Falls: no data for *Lasius*. Unsourced belief: workers on the ceiling of a
  chamber fall more often when carrying loads.
- Passing rules in *Lasius* tunnels (who gives way, lane formation): nothing
  found.

## Implications for the model

- Surface walking in any orientation (plan section 3.2) is consistent with the
  evidence. No floor preference need be built in; none is supported.
- A local rule for heading on a sloped surface that matches (1): turning
  probability depends on the angle between the heading and the local line of
  steepest slope, with longer persistence when aligned. This needs only the
  surface normal and gravity, both local. It is optional for v2.0 and should
  be a named variant, because its effect on nest shape is unknown.
- **Do not port the bridge U-turn asymmetry into the nest** without a control.
  It is a foraging observation.
- Speed: one thermal scalar, and no up/down asymmetry (1)(2). A slope penalty
  on open surfaces is supported for steep inclines (1) but not for tunnels
  (3); with 1 cm voxels every tunnel is wider than 1.3 body lengths, so the
  fire-ant bracing result cannot be represented geometrically and should not
  be imitated numerically.
- Crowding in tunnels: the plan has no hard collisions. The evidence says
  narrow-tunnel traffic is limited by obstruction and contact pauses (4), and
  that turning back at a crowded face is what regulates digging (5)(6). A
  sensed-crowding rule "if the way ahead is full, turn round" is local and is
  the same signal note 12 uses for digging. It should be one sense with one
  definition, not two.
- At 1 cm voxels a tunnel voxel can hold many ants side by side (a worker is
  about 4 mm long (10)); the two-ants-per-cell capacity that makes tunnels
  self-limiting in (6) has no natural equivalent. This is the same resolution
  problem as in note 11 and should be stated with it.

### Candidate validation targets

| Quantity | Target | Source |
|---|---|---|
| Up versus down speed on a slope | No difference | *L. niger* (1)(2) |
| Speed on a 60° open incline relative to flat | about one third | *L. niger* (1) |
| Heading distribution on an incline | Increasingly aligned with steepest slope as tilt increases | *L. niger* (1) |
| Collective choice between an ascending and a descending branch | Ascending chosen (13 of 14) | *L. niger* (2); only if the U-turn variant is implemented |
| Tunnel width for two-way traffic | about 2 mm; one-way width about antennal spread | *L. flavus* (7), *L. niger* (8); sub-voxel |

Invention that must be declared free: any floor, wall or ceiling weighting;
any fall probability; pheromone behaviour on non-horizontal surfaces; tunnel
capacity per voxel.

## Sources

1. Khuong A., Lecheval V., Fournier R., Blanco S., Weitz S., Bezian J.-J.,
   Gautrais J. (2013). How do ants make sense of gravity? A Boltzmann walker
   analysis of *Lasius niger* trajectories on various inclines. *PLoS ONE*
   8(10): e76531. **[full, first 100,000 characters]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC3812222/
2. Bles O., Lozet N., de Biseau J.-C., Campo A., Deneubourg J.-L. (2017).
   Effect of the land area elevation on the collective choice in ants.
   *Scientific Reports* 7: 8745. **[full]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC5562813/
3. Gravish N., Monaenkova D., Goodisman M. A. D., Goldman D. I. (2013).
   Climbing, falling, and jamming during ant locomotion in confined
   environments. *PNAS* 110(24): 9746–9751. **[full]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC3683784
4. Georgia Tech group (2015), paper on fire-ant traffic in glass tunnels,
   *Soft Matter* 11(33); authors and title not retrieved. **[sec: abstract as
   returned by search; publisher page refused the fetch]**
   https://pubs.rsc.org/en/content/articlelanding/2015/sm/c5sm00693g
5. Aguilar J. and co-authors (2018). Collective clog control: optimizing
   traffic flow in confined biological and robophysical excavation. *Science*
   361: 672. **[sec]**
   https://crablab.gatech.edu/pages/publications/pdf/science-2018.pdf
6. Avinery R., Aina K. O., Dyson C. J., Kuan H.-S., Betterton M. D., Goodisman
   M. A. D., Goldman D. I. (2023). Agitated ants: regulation and
   self-organization of incipient nest excavation via collisional cues. *J. R.
   Soc. Interface* 20: 20220597. **[full]**
   https://crablab.gatech.edu/pages/publications/pdf/ram_interface_2023.pdf
7. Minter N. J., Franks N. R., Robson Brown K. A. (2012). Morphogenesis of an
   extended phenotype: four-dimensional ant nest architecture. *J. R. Soc.
   Interface* 9: 586–595. **[full]**
   https://pmc.ncbi.nlm.nih.gov/articles/PMC3262427
8. Tůma J., Frouz J. (2015). Nest building activity and bioturbation of the ant
   *Lasius niger* (L.). EGU2015-14899. **[full abstract]**
   https://meetingorganizer.copernicus.org/EGU2015/EGU2015-14899.pdf
9. Monaenkova D., Gravish N., Rodriguez G., Kutner R., Goodisman M. A. D.,
   Goldman D. I. (2015). Behavioral and mechanical determinants of collective
   subsurface nest excavation. *J. Exp. Biol.* 218: 1295–1305. **[full]**
   https://cbid.gatech.edu/wp-content/uploads/2018/04/Monaenkova-2015.pdf
10. Khuong A., Gautrais J., Perna A., Sbaï C., Combe M., Kuntz P., Jost C.,
    Theraulaz G. (2016). Stigmergic construction and topochemical information
    shape ant nest architecture. *PNAS* 113: 1303–1308. **[full]**
    https://pmc.ncbi.nlm.nih.gov/articles/PMC4747701
