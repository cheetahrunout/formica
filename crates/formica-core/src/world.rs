//! A run: the world, the ants in it, and the tick (plan 3.7). A tick has two phases. First
//! every ant that is awake decides, on her own, from the world as the last tick left it; this
//! may be done by many threads and changes nothing. Then what they decided is done, one ant
//! after another, in an order that threads have no part in. So a run is the same at any number
//! of them.
use crate::draw::*;
use crate::edit::*;
use crate::field::*;
use crate::hash::Hash;
use crate::marks::*;
use crate::near::*;
use crate::params::Params;
use crate::rest::*;
use crate::senses::*;
use crate::settle::*;
use crate::store::*;
use crate::units::*;
use crate::vec::*;
use crate::walk::*;
use std::sync::{Barrier, Mutex, RwLock};

/// `MOTION_DT`, in motion-seconds.
pub const TICK: f64 = 1.0 / 60.0;
/// How far the field that workers read reaches, in mm.
const BAND: f64 = 1.2;

#[derive(Clone, Copy, Debug)]
pub struct Ant {
    /// Never given to another, also after her death.
    pub id: u32,
    pub pose: Pose,
    /// She carries a pellet.
    pub load: bool,
    /// She stays where she is (spec 19 step 6).
    pub stays: bool,
    /// Ticks she has been blocked on end (spec 16 step 7). No ant reads it.
    pub blocked: u32,
    /// Whether there was open sky when she last looked about her, and how many mm she walks
    /// before she looks again (spec 16 step 19a).
    pub sky: bool,
    look: f32,
    /// Staying: when `World::next` comes nothing happens, she only draws again.
    redraws: bool,
}

/// What an ant would do in this tick.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wish {
    /// Turn by this angle and walk this far, in mm.
    pub turn: f32,
    pub walk: f32,
    pub act: Option<Act>,
    /// Stay from now on.
    pub stay: bool,
    /// Marks to lay on the way, per mm walked, in the order of `Mark`.
    pub lay: [f32; LAID],
}

/// Random numbers for one ant in one tick.
#[derive(Clone, Copy)]
pub struct Chance { seed: u64, tick: u64, who: u32 }
impl Chance {
    #[inline] pub fn draw(&self, s: Stream, n: u32) -> u64 { draw(self.seed, self.tick, self.who, s, n) }
    /// Does something with this rate per motion-second happen in this tick?
    #[inline] pub fn happens(&self, rate: f64, n: u32) -> bool { rate > 0.0 && share(self.draw(Stream::Chance, n)) < 1.0 - libm::exp(-rate * TICK) }
    /// The same with a rate that takes work to find but is never above `most`: it is asked for
    /// only when the draw leaves it open, which is seldom.
    #[inline] pub fn happens_at(&self, most: f64, n: u32, rate: impl FnOnce() -> f64) -> bool {
        self.happens(most, n) && { let r = rate(); assert!(r <= most, "a rate of {r}, and at most {most}"); self.happens(r, n) }
    }
}

/// The program every worker follows. It is given herself and what she senses, and no more: the
/// world is not among its arguments.
pub trait Program: Sync {
    /// She walks.
    fn walks(&self, me: &Ant, senses: &Senses, p: &Params, chance: &Chance) -> Wish;
    /// She stays: what can happen to her, and at which rates. She is asked again whenever
    /// something she senses by contact has changed.
    fn rates(&self, me: &Ant, senses: &Senses, p: &Params) -> Rates;
    /// One of those that were added at most: what it is now.
    fn rate(&self, _: &Ant, _: &Senses, _: &Params, _which: usize) -> f64 { unreachable!("no rate was added at most") }
    /// And it has happened. If the wish is not to stay, she walks from now on.
    fn happens(&self, me: &Ant, which: usize) -> Wish;
}

impl Ground for World {
    fn store(&self) -> &Store { &self.store }
    /// Nearer to an outline than half a voxel: to her beads, and to the pieces that join them.
    fn in_way(&self, v: Vox, who: &mut Vec<u32>) {
        let p = self.middle(v);
        let least = self.body.r + (self.store.shape.res.mm() / 2.0) as f32;
        self.who.around(p, self.body.arm + least, |o| {
            let b = &self.ants[self.index(o.id)].pose;
            let on = |a: P, b: P| { let (along, to) = (sub(b, a), sub(p, a)); let t = (dot(to, along) / dot(along, along)).clamp(0.0, 1.0); let d = sub(to, mul(along, t)); dot(d, d) < least * least };
            if on(b.middle.at, b.head.at) || on(b.middle.at, b.gaster.at) { who.push(o.id); }
        });
    }
    /// Who only stays has not. Who began to in this tick has yet to draw.
    fn has_moved(&self, id: u32) -> bool { self.ants.binary_search_by_key(&id, |a| a.id).map_or(true, |i| !self.ants[i].stays || self.ants[i].redraws) }
    /// By the same measure as any other edit (see `World::act`).
    fn shift(&mut self, from: Vox, to: Vox) -> Result<Vec<Flip>, Vec<u32>> {
        let (done, units) = self.store.shift(from, to);
        let near = if done.flips.is_empty() { vec![] } else {
            self.field.update(&self.store, &done.flips, &mut self.work);
            self.near(&done.flips)
        };
        let tight: Vec<u32> = near.iter().filter(|i| !self.still_fits(&self.ants[**i])).map(|i| self.ants[*i].id).collect();
        if !tight.is_empty() {
            let flips = self.store.unshift(from, to, units).flips;
            self.field.update(&self.store, &flips, &mut self.work);
            return Err(tight);
        }
        self.edges(&done);
        self.stir(&done.flips, near, None);
        Ok(done.flips)
    }
}

/// What one ant decided.
struct Intent { of: usize, ant: Ant, next: u64, act: Option<Act>, lay: [f32; LAID], dabs: std::ops::Range<usize> }
/// What one thread's ants decided, the strips they mark, and who of those that stay they came
/// to touch or no longer touch.
#[derive(Default)]
struct Part { intents: Vec<Intent>, dabs: Vec<Dab>, touched: Vec<u32>, near: Vec<Other>, touch: Vec<u32> }

pub struct World {
    pub seed: u64,
    pub tick: u64,
    pub params: Params,
    pub store: Store,
    /// Worked out from `store`, never saved.
    pub field: Field,
    pub marks: Marks,
    pub(crate) sky: Sky,
    /// Loose spoil that may still move.
    pub loose: Settling,
    pub(crate) who: Near,
    body: Body,
    /// In the order of their ids.
    ants: Vec<Ant>,
    /// For each of them the tick of her next event, 0 while she walks. Beside `ants`, because
    /// all of it is read every tick.
    next: Vec<u64>,
    /// Their places in `ants` in the order they stand in the nest, renewed now and then. Neighbours
    /// read the same ground, so this saves time; nothing else depends on it.
    order: Vec<u32>,
    /// And from which tick on her presence is not in the marks yet: who stays is counted when
    /// she leaves, or at the end of the day.
    since: Vec<u64>,
    born: u32,
    work: Work,
    /// For the observer; nothing in the model reads it.
    pub seen: Seen,
}
/// What has happened so far. Every one of these must happen in some test.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Seen {
    /// By `Act`.
    pub done: [u64; 4],
    /// Digs at the floor or a side of the world (spec 01 step 18).
    pub at_edge: u64,
    /// Times loose spoil slid or fell, and ticks in which more would have than may.
    pub slides: u64,
    pub full: u64,
    /// Acts for which there was no soil or no room; and by `Act`.
    pub refused: u64,
    pub not: [u64; 4],
    /// Of those, the edits taken back because they left a body no room.
    pub taken_back: u64,
    pub falls: u64,
    /// Staying ants who drew again because the ground at their feet changed, and because someone
    /// came into contact with them or left it.
    pub disturbed: u64,
    pub touched: u64,
}

impl Seen { fn refuse(&mut self, act: Act) { self.refused += 1; self.not[act as usize] += 1; } }

impl World {
    pub fn new(store: Store, params: Params, seed: u64, threads: usize) -> World {
        let field = Field::new(&store, BAND, threads);
        let body = Body::worker(&params, store.shape.res);
        let marks = Marks::new(&store.shape, &params);
        let who = Near::new(&store.shape);
        World { seed, tick: 0, loose: Settling::new(&store, params.settle_reach, params.spoil_repose), params, store, field, marks, sky: Sky::default(), who, body, ants: vec![], next: vec![], order: vec![], since: vec![], born: 0, work: Work::default(), seen: Seen::default() }
    }
    pub fn ants(&self) -> &[Ant] { &self.ants }
    pub(crate) fn body(&self) -> &Body { &self.body }
    /// Will the coming tick look at her?
    pub fn is_due(&self, id: u32) -> bool { self.next[self.index(id)] <= self.tick }
    /// How many stay.
    pub fn resting(&self) -> usize { self.next.iter().filter(|n| **n > 0).count() }

    /// A new worker on the surface nearest to a place, heading one of a few ways that fit.
    pub fn add(&mut self, at: P) -> Option<u32> {
        let chance = self.chance(self.born);
        (0..32).find_map(|n| {
            let a = std::f64::consts::TAU * share(chance.draw(Stream::Blocked, 1 + n));
            self.add_facing(at, [libm::cos(a) as f32, libm::sin(a) as f32, 0.1])
        })
    }
    /// The same with a heading, or nobody if she does not fit.
    pub fn add_facing(&mut self, at: P, way: P) -> Option<u32> {
        let id = self.born;
        let pose = self.field.pose(&self.body, self.field.stand(at, way, self.body.r));
        if !self.field.fits(&self.body, &pose) { return None; }
        self.born += 1;
        self.ants.push(Ant { id, pose, load: false, stays: false, blocked: 0, sky: false, look: 0.0, redraws: false });
        self.next.push(0);
        self.since.push(self.tick);
        self.order.push(self.order.len() as u32);
        self.who.put(Other { id, stays: false, at: pose.middle.at, way: pose.middle.way });
        self.felt(id, None, Some(&pose.middle), self.tick);
        Some(id)
    }
    /// What she carried is the caller's to put down first.
    pub fn remove(&mut self, id: u32) -> Option<Ant> {
        let i = self.ants.binary_search_by_key(&id, |a| a.id).ok()?;
        self.count(i);
        self.since.remove(i);
        self.next.remove(i);
        let a = self.ants.remove(i);
        self.sort();
        self.who.take(id);
        self.felt(id, Some(&a.pose.middle), None, self.tick);
        Some(a)
    }

    /// By the bits of their coordinates in turn, 4 mm at a time (Morton order).
    fn sort(&mut self) {
        let key = |i: u32| {
            let c = self.ants[i as usize].pose.middle.at.map(|x| x as u64 >> 2);
            (0..10).fold(0u64, |k, b| k | (c[0] >> b & 1) << (3 * b) | (c[1] >> b & 1) << (3 * b + 1) | (c[2] >> b & 1) << (3 * b + 2))
        };
        let mut all: Vec<(u64, u32)> = (0..self.ants.len() as u32).map(|i| (key(i), i)).collect();
        all.sort_unstable();
        self.order = all.into_iter().map(|x| x.1).collect();
    }

    fn chance(&self, who: u32) -> Chance { Chance { seed: self.seed, tick: self.tick, who } }
    /// She stays, and what she senses may have changed: on this tick she draws again.
    fn draw_again(&mut self, i: usize, on: u64) { if self.ants[i].stays { self.ants[i].redraws = true; self.next[i] = on; } }
    fn index(&self, id: u32) -> usize { self.ants.binary_search_by_key(&id, |a| a.id).expect("an ant who is there") }

    /// Farther apart than this two ants cannot touch.
    fn reach(&self) -> f32 { 2.0 * (self.body.arm + self.body.r) + self.params.contact_gap as f32 }
    /// Are two in contact (spec 16 step 17)? Their outlines are near enough, and no ground is
    /// between them: a wall 1 mm thick is no thicker than `CONTACT_GAP`. Worked out from the
    /// lower id, so that both of them find the same.
    #[inline] fn touch(&self, id: u32, a: &Stand, o: &Other) -> bool {
        let h = self.body.arm;
        let (middle, d2) = if id < o.id { between(a.at, a.way, o.at, o.way, h) } else { between(o.at, o.way, a.at, a.way, h) };
        let (thick, most) = (2.0 * self.body.r, 2.0 * self.body.r + self.params.contact_gap as f32);
        // A tenth of a mm: past the lip of an edge they still touch.
        d2 < most * most && (d2 <= thick * thick || self.field.at(middle).0 > -0.1)
    }
    /// Everyone she touched or touches draws again, if that has changed: when she falls, comes or
    /// goes. (Who walks sees to it herself, in `decide`.)
    fn felt(&mut self, id: u32, was: Option<&Stand>, is: Option<&Stand>, on: u64) {
        let mut all = vec![];
        for s in [was, is].into_iter().flatten() { self.who.around(s.at, self.reach(), |o| if o.stays && o.id != id { all.push(o); }); }
        all.sort_unstable_by_key(|o| o.id);
        all.dedup_by_key(|o| o.id);
        for o in all {
            let touch = |s: Option<&Stand>| s.is_some_and(|s| self.touch(id, s, &o));
            if touch(was) != touch(is) { self.draw_again(self.index(o.id), on); self.seen.touched += 1; }
        }
    }
    /// Who touches her, and who might after a step of this tick, both in the order of ids.
    #[inline] fn contacts(&self, a: &Ant, near: &mut Vec<Other>, touch: &mut Vec<u32>) {
        near.clear();
        touch.clear();
        self.who.around(a.pose.middle.at, self.reach() + STRIDE, |o| if o.id != a.id { near.push(o) });
        near.sort_unstable_by_key(|o| o.id);
        touch.extend(near.iter().filter(|o| self.touch(a.id, &a.pose.middle, o)).map(|o| o.id));
    }
    /// What one ant senses now: for tests and for whoever watches.
    pub fn senses<R>(&self, id: u32, f: impl FnOnce(&Ant, &Senses) -> R) -> R {
        let (me, mut near, mut touch) = (&self.ants[self.index(id)], vec![], vec![]);
        self.contacts(me, &mut near, &mut touch);
        f(me, &Senses { w: self, me, touch: &touch, looks: true })
    }
    /// Does she sense open sky from here (spec 16 step 20)?
    fn is_open(&self, p: &Pose) -> bool { self.sky.is_open(&self.field, p.middle.at, self.params.sky_height as f32, self.params.sky_open_frac) }
    /// A mark on the surface under a bead.
    pub(crate) fn read(&self, s: &Stand, m: Mark) -> f32 { self.marks.read(madd(s.at, s.up, -self.body.r), s.up, m) }

    /// The surface under her middle bead.
    fn foot(&self, p: &Pose) -> P { madd(p.middle.at, p.middle.up, -self.body.r) }
    /// Her presence where she is, up to now.
    fn count(&mut self, i: usize) {
        let p = self.ants[i].pose;
        let ticks = self.tick - std::mem::replace(&mut self.since[i], self.tick);
        self.marks.count(&self.store, self.foot(&p), p.middle.up, ticks);
    }

    /// The first phase, for one ant.
    fn decide(&self, of: usize, program: &impl Program, part: &mut Part) {
        let Part { intents, dabs, touched, near, touch } = part;
        let mut ant = self.ants[of];
        let chance = self.chance(ant.id);
        let mut out = Intent { of, ant, next: 0, act: None, lay: [0.0; LAID], dabs: dabs.len()..dabs.len() };
        self.contacts(&ant, near, touch);
        let looks = !ant.stays && ant.look <= 0.0;
        // What she went too far this time is taken off the next, or it would matter how far she
        // goes in a tick.
        if looks { (ant.sky, ant.look) = (self.is_open(&ant.pose), (ant.look + self.params.look_every as f32).max(0.0)); }
        let me = ant;
        let senses = Senses { w: self, me: &me, touch, looks };

        let wish = if !ant.stays { program.walks(&ant, &senses, &self.params, &chance) } else {
            // Rest is a drawn time (spec 19 step 6a). When she draws, this tick is the first on
            // which something can happen, so the draw stands for a roll on every tick from now.
            let rates = program.rates(&ant, &senses, &self.params);
            match rates.comes(TICK, !ant.redraws, |s, n| chance.draw(s, n), |which| program.rate(&ant, &senses, &self.params, which)) {
                Comes::Now(which) => program.happens(&ant, which),
                Comes::After(wait) => {
                    let longest = (self.params.rest_redraw / TICK).round() as u64;
                    out.ant.redraws = wait > longest;
                    out.next = self.tick + wait.min(longest);
                    intents.push(out);
                    return;
                }
            }
        };
        if wish.walk > 0.0 {
            let half_turn_or_so = || (std::f64::consts::PI * (0.5 + share(chance.draw(Stream::Blocked, 0)))) as f32;
            assert!(wish.walk <= STRIDE, "{} mm in a tick", wish.walk);
            // Steep ground slows her under open sky, underground none does (spec 16 step 11).
            let far = wish.walk * if ant.sky { slope_factor(ant.pose.middle.up, &self.params) } else { 1.0 };
            let (pose, went) = self.field.advance(&self.body, &ant.pose, wish.turn, far, half_turn_or_so);
            // By the distance she has gone: who only turned lays nothing.
            if went == Went::On && wish.lay != [0.0; LAID] { self.marks.strip(&self.field, self.foot(&ant.pose), self.foot(&pose), add(ant.pose.middle.up, pose.middle.up), dabs); }
            // Who stays and feels her come or go draws again.
            for o in near.iter().filter(|o| o.stays) {
                let before = touch.binary_search(&o.id).is_ok();
                if self.touch(ant.id, &pose.middle, o) != before { touched.push(o.id); }
            }
            ant.pose = pose;
            if went == Went::On { ant.look -= far; ant.blocked = 0; } else { ant.blocked += 1; }
        }
        // What she will draw from is what she senses when the tick is over.
        (ant.stays, ant.redraws) = (wish.stay, wish.stay);
        out.next = if ant.stays { self.tick + 1 } else { 0 };
        (out.ant, out.act, out.lay, out.dabs.end) = (ant, wish.act, wish.lay, dabs.len());
        intents.push(out);
    }
    /// One thread's share of the first phase.
    fn decide_part(&self, part: usize, parts: usize, program: &impl Program, out: &mut Part) {
        out.intents.clear();
        out.dabs.clear();
        out.touched.clear();
        let now = self.tick;
        let (from, to) = (self.order.len() * part / parts, self.order.len() * (part + 1) / parts);
        for of in &self.order[from..to] { let of = *of as usize; if self.next[of] <= now { self.decide(of, program, out); } }
    }

    /// The second phase: first everyone moves and lays her marks, in an order that makes no
    /// difference. Then those who act do so, one after another in an order drawn anew
    /// in every tick: ids follow age, and nobody should come first for being older. Last comes
    /// what is due at the end of a tick.
    fn apply<'a>(&mut self, parts: impl Iterator<Item = &'a Part> + Clone) {
        for p in parts.clone() { for i in &p.intents {
            self.count(i.of);
            self.ants[i.of] = i.ant;
            self.next[i.of] = i.next;
            self.who.shift(other(&i.ant));
            if !i.dabs.is_empty() { self.marks.lay(&self.store, &p.dabs[i.dabs.clone()], &i.lay, self.chance(i.ant.id).draw(Stream::Lay, 0)); }
        }}
        for id in parts.clone().flat_map(|p| &p.touched) {
            let i = self.index(*id);
            self.draw_again(i, self.tick + 1);
            self.seen.touched += 1;
        }
        let mut acts: Vec<(u64, usize, Act)> = parts.flat_map(|p| &p.intents).filter_map(|i| Some((self.chance(i.ant.id).draw(Stream::Turn, 0), i.of, i.act?))).collect();
        acts.sort_unstable_by_key(|a| (a.0, a.1));
        for (_, of, act) in acts { self.act(of, act); }
        self.settle();
        self.tick += 1;
        if self.tick % 100 == 0 { self.sort(); }
        if self.marks.is_day(self.tick) { for i in 0..self.ants.len() { self.count(i); } }
        self.marks.on(self.seed, self.tick);
    }
    /// Whoever comes later in the tick finds the world as those before her left it, so two can
    /// never take the same soil or fill the same place.
    fn act(&mut self, of: usize, act: Act) {
        let ant = self.ants[of];
        assert_eq!(ant.load, !act.takes(), "she carries one pellet or none");
        let key = self.chance(ant.id).draw(Stream::EditTie, 0);
        let head = ant.pose.head;
        let point = |p: P| fine(p.map(|x| x as f64));
        // The surface nearest her head, and a little beyond it.
        let (d, slope) = self.field.at(head.at);
        let wall = point(madd(head.at, unit(slope), -(d + 0.05)));
        let plan = match act {
            Act::Dig => self.store.plan_dig(wall, key),
            Act::Lift => self.store.plan_lift(point(head.at), key),
            Act::Drop => self.store.plan_drop(point(head.at), key, |v| self.is_clear(v)),
            Act::Fill => self.store.plan_fill(wall, point(head.at), key, |v| self.is_clear(v)),
        };
        let Ok(plan) = plan else { self.seen.refuse(act); return };
        let done = self.store.carry_out(&plan);
        let flips = done.flips.clone();
        self.field.update(&self.store, &flips, &mut self.work);
        let near = if flips.is_empty() { vec![] } else { self.near(&flips) };
        // The enclosure test (spec 01 step 14), by the same measure that ants walk by. `is_clear`
        // has kept most places near a body out, but distance is read between voxels: ground and
        // new spoil together can come out nearer than either.
        if !act.takes() && near.iter().any(|i| !self.still_fits(&self.ants[*i])) {
            let flips = self.store.undo(&plan).flips;
            self.field.update(&self.store, &flips, &mut self.work);
            self.seen.refuse(act);
            self.seen.taken_back += 1;
            return;
        }
        self.seen.done[act as usize] += 1;
        self.ants[of].load = act.takes();
        self.edges(&done);
        let places: Vec<Vox> = plan.places.iter().map(|p| p.0).collect();
        self.loose.changed(&self.store, &places, &flips);
        self.stir(&flips, near, (act == Act::Dig).then_some(self.marks.day(self.tick)));
    }
    /// Spec 01 steps 17 and 18: a full world ends the run, and its floor and sides are counted.
    fn edges(&mut self, done: &Done) {
        assert!(!done.at_top, "tick {}: spoil has reached the top of the air", self.tick);
        self.seen.at_edge += done.at_edge as u64;
    }
    /// All that hangs on the ground that has changed: the marks, and those who stood on it.
    /// `near` is who they are.
    fn stir(&mut self, flips: &[Flip], near: Vec<usize>, dug: Option<u32>) {
        // Until now they were on the ground as it was.
        for i in &near { self.count(*i); }
        self.marks.changed(&self.store, flips, dug);
        // Those who stand where the ground has changed: they fall if it is gone (spec 16 step 8),
        // and who stays draws again (spec 19 step 6a).
        for i in near {
            let a = self.ants[i];
            if self.field.is_adrift(&self.body, a.pose.middle.at) {
                (self.ants[i].pose, self.ants[i].look) = (self.fallen(&a), 0.0);
                self.seen.falls += 1;
                let a_now = self.ants[i];
                self.who.shift(other(&a_now));
                self.felt(a.id, Some(&a.pose.middle), Some(&a_now.pose.middle), self.tick + 1);
            }
            if a.stays { self.draw_again(i, self.tick + 1); self.seen.disturbed += 1; }
        }
        // Whether two touch depends on the ground halfway between them, which may have changed
        // with neither of them on it. To draw again once too often changes no chance. Four voxels:
        // a flip farther off cannot move a surface past the place that is asked about.
        let Some((lo, hi)) = flips.iter().map(|f| (f.at, f.at)).reduce(|a, b| ([0, 1, 2].map(|k| a.0[k].min(b.0[k])), [0, 1, 2].map(|k| a.1[k].max(b.1[k])))) else { return };
        let (lo, hi) = (self.middle(lo), self.middle(hi));
        let half = mul(sub(hi, lo), 0.5);
        let far = dot(half, half).sqrt() + self.reach() / 2.0 + 4.0 * self.store.shape.res.mm() as f32;
        let mut all = vec![];
        self.who.around(add(lo, half), far, |o| if o.stays { all.push(o); });
        for o in all {
            let mut alone = true;
            self.who.around(o.at, self.reach(), |x| alone &= x.id == o.id);
            if !alone { self.draw_again(self.index(o.id), self.tick + 1); }
        }
    }
    /// Loose spoil slides and falls (spec 17 steps 9 to 11), when everyone has done what she does
    /// in this tick.
    fn settle(&mut self) {
        if self.loose.is_empty() { return; }
        let mut loose = std::mem::take(&mut self.loose);
        let done = loose.settle(self, self.params.settle_max as u64, draw(self.seed, self.tick, 0, Stream::Settle, 0));
        self.loose = loose;
        self.seen.slides += done.moves;
        self.seen.full += done.full as u64;
    }
    fn still_fits(&self, a: &Ant) -> bool {
        let room = beads(&a.pose).map(|b| self.field.at(b).0).fold(f32::MAX, f32::min);
        self.field.fits(&self.body, &Pose { room, ..a.pose })
    }
    fn middle(&self, v: Vox) -> P { let mm = self.store.shape.res.mm(); v.map(|c| ((c as f64 + 0.5) * mm) as f32) }
    /// Is a voxel outside every body (spec 01 step 14)?
    fn is_clear(&self, v: Vox) -> bool { let mut who = vec![]; self.in_way(v, &mut who); who.is_empty() }
    /// Whose body touches the ground that changed, in the order of their ids.
    fn near(&self, flips: &[Flip]) -> Vec<usize> {
        let mm = self.store.shape.res.mm() as f32;
        let at: Vec<P> = flips.iter().map(|f| self.middle(f.at)).collect();
        // Two voxels: between them is where a distance is read.
        let near = self.body.r + 2.0 * mm;
        // No bead is farther from her middle than her arm.
        let mut all = vec![];
        for p in &at { self.who.around(*p, self.body.arm + near, |o| all.push(o.id)); }
        all.sort_unstable();
        all.dedup();
        all.into_iter().map(|id| self.index(id)).filter(|i| beads(&self.ants[*i].pose).any(|b| at.iter().any(|q| { let d = sub(b, *q); dot(d, d) < near * near }))).collect()
    }
    /// The pose she lands in: with her heading, or the nearest to it of sixteen that fits.
    fn fallen(&self, a: &Ant) -> Pose {
        let s = self.field.fall(&self.body, a.pose.middle);
        let side = cross(s.up, s.way);
        (0..16).map(|k| {
            let angle = ((k + 1) / 2) as f32 * std::f32::consts::PI / 8.0 * if k % 2 == 1 { 1.0 } else { -1.0 };
            self.field.pose(&self.body, Stand { way: add(mul(s.way, libm::cosf(angle)), mul(side, libm::sinf(angle))), ..s })
        }).find(|p| self.field.fits(&self.body, p)).unwrap_or(a.pose)
    }

    /// Runs on, calling `each` after every tick.
    pub fn run(&mut self, ticks: u64, threads: usize, program: &impl Program, mut each: impl FnMut(&World)) {
        if threads <= 1 {
            let mut mine = Part::default();
            for _ in 0..ticks { self.decide_part(0, 1, program, &mut mine); self.apply([&mine].into_iter()); each(self); }
            return;
        }
        let parts: Vec<Mutex<Part>> = (0..threads).map(|_| Mutex::default()).collect();
        let (begin, end) = (Barrier::new(threads), Barrier::new(threads));
        let world = RwLock::new(self);
        let decide = |k: usize| {
            let _guard = OrAbort;
            begin.wait();
            world.read().unwrap().decide_part(k, threads, program, &mut parts[k].lock().unwrap());
            end.wait();
        };
        std::thread::scope(|s| {
            for k in 1..threads { let decide = &decide; s.spawn(move || for _ in 0..ticks { decide(k); }); }
            for _ in 0..ticks {
                decide(0);
                let _guard = OrAbort;
                let mut w = world.write().unwrap();
                let all: Vec<_> = parts.iter().map(|p| p.lock().unwrap()).collect();
                w.apply(all.iter().map(|p| &**p));
                each(&w);
            }
        });
    }

    /// The whole state that is saved, and nothing that is worked out from it.
    pub fn hash(&self) -> u64 {
        let mut h = Hash::NEW;
        for x in [self.seed, self.tick, self.born as u64, self.ants.len() as u64] { h.add(x); }
        self.store.hash(&mut h);
        self.marks.hash(&mut h);
        self.loose.hash(&mut h);
        for ((a, next), since) in self.ants.iter().zip(&self.next).zip(&self.since) {
            h.add(a.id as u64 | (a.load as u64) << 32 | (a.stays as u64) << 33 | (a.redraws as u64) << 34 | (a.sky as u64) << 35);
            h.number(a.look);
            h.add(*next);
            h.add(*since);
            h.add(a.blocked as u64);
            for s in [a.pose.middle, a.pose.head, a.pose.gaster] { for v in [s.at, s.way, s.up] { for x in v { h.number(x); } } }
        }
        h.value()
    }
    /// T-INV-04, T-INV-06 and T-INV-14: the ledger closes, no body is in the ground, and the
    /// marks add up. (That no spoil is forgotten takes a look at every voxel: `loose.check`.)
    pub fn check(&self) -> Result<(), String> {
        let held = self.ants.iter().filter(|a| a.load).count() as u32;
        if self.store.stock().sum() != 0 || self.store.recount(held) != self.store.stock() { return Err(format!("tick {}: soil is astray: {:?}", self.tick, self.store.stock())); }
        self.marks.check(&self.store).map_err(|e| format!("tick {}: {e}", self.tick))?;
        match self.ants.iter().find(|a| !self.still_fits(a)) {
            Some(a) => Err(format!("tick {}: ant {} does not fit: {:?}", self.tick, a.id, a.pose)),
            None => Ok(()),
        }
    }
}
fn other(a: &Ant) -> Other { Other { id: a.id, stays: a.stays, at: a.pose.middle.at, way: a.pose.middle.way } }
fn beads(p: &Pose) -> impl Iterator<Item = P> { [p.middle.at, p.head.at, p.gaster.at].into_iter() }

/// A thread that fails would leave the others waiting for ever.
struct OrAbort;
impl Drop for OrAbort { fn drop(&mut self) { if std::thread::panicking() { std::process::abort(); } } }
