//! A run: the world, the ants in it, and the tick (plan 3.7). A tick has two phases. First
//! every ant that is awake decides, on her own, from the world as the last tick left it; this
//! may be done by many threads and changes nothing. Then what they decided is done, one ant
//! after another in the order of their ids. So a run is the same at any number of threads.
use crate::draw::*;
use crate::edit::*;
use crate::field::*;
use crate::hash::Hash;
use crate::marks::*;
use crate::params::Params;
use crate::rest::Rates;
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
}

/// The program every worker follows. It is given herself and what she senses, and no more: the
/// world is not among its arguments. (Her senses come with step 5.5.)
pub trait Program: Sync {
    /// She walks.
    fn walks(&self, me: &Ant, p: &Params, chance: &Chance) -> Wish;
    /// She stays: what can happen to her, and at which rates.
    fn rates(&self, me: &Ant) -> Rates;
    /// And it has happened. If the wish is not to stay, she walks from now on.
    fn happens(&self, me: &Ant, which: usize) -> Wish;
}

/// What one ant decided.
struct Intent { of: usize, ant: Ant, next: u64, act: Option<Act>, lay: [f32; LAID], dabs: std::ops::Range<usize> }
/// What one thread's ants decided, and the strips they mark.
#[derive(Default)]
struct Part { intents: Vec<Intent>, dabs: Vec<Dab> }

pub struct World {
    pub seed: u64,
    pub tick: u64,
    pub params: Params,
    pub store: Store,
    /// Worked out from `store`, never saved.
    pub field: Field,
    pub marks: Marks,
    body: Body,
    /// In the order of their ids.
    ants: Vec<Ant>,
    /// For each of them the tick of her next event, 0 while she walks. Beside `ants`, because
    /// all of it is read every tick.
    next: Vec<u64>,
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
    pub done: [u64; 3],
    /// Acts for which there was no soil or no room.
    pub refused: u64,
    /// Of those, the edits taken back because they left a body no room.
    pub taken_back: u64,
    pub falls: u64,
    /// Staying ants who drew again because the ground at their feet changed.
    pub disturbed: u64,
}

impl World {
    pub fn new(store: Store, params: Params, seed: u64, threads: usize) -> World {
        let field = Field::new(&store, BAND, threads);
        let body = Body::worker(&params, store.shape.res);
        let marks = Marks::new(&store.shape, &params);
        World { seed, tick: 0, params, store, field, marks, body, ants: vec![], next: vec![], since: vec![], born: 0, work: Work::default(), seen: Seen::default() }
    }
    pub fn ants(&self) -> &[Ant] { &self.ants }
    /// How many stay.
    pub fn resting(&self) -> usize { self.next.iter().filter(|n| **n > 0).count() }

    /// A new worker on the surface nearest to a place, heading one of a few ways that fit.
    pub fn add(&mut self, at: P) -> Option<u32> {
        let id = self.born;
        let chance = self.chance(id);
        let pose = (0..32).find_map(|n| {
            let a = std::f64::consts::TAU * share(chance.draw(Stream::Blocked, 1 + n));
            let pose = self.field.pose(&self.body, self.field.stand(at, [libm::cos(a) as f32, libm::sin(a) as f32, 0.1], self.body.r));
            self.field.fits(&self.body, &pose).then_some(pose)
        })?;
        self.born += 1;
        self.ants.push(Ant { id, pose, load: false, stays: false, blocked: 0, redraws: false });
        self.next.push(0);
        self.since.push(self.tick);
        Some(id)
    }
    /// What she carried is the caller's to put down first.
    pub fn remove(&mut self, id: u32) -> Option<Ant> {
        let i = self.ants.binary_search_by_key(&id, |a| a.id).ok()?;
        self.count(i);
        self.since.remove(i);
        self.next.remove(i);
        Some(self.ants.remove(i))
    }

    fn chance(&self, who: u32) -> Chance { Chance { seed: self.seed, tick: self.tick, who } }
    /// When something next happens to an ant who stays, from this tick on.
    fn rest(&self, ant: &mut Ant, program: &impl Program) -> u64 {
        let longest = (self.params.rest_redraw / TICK).round() as u64;
        let wait = program.rates(ant).wait(TICK, self.chance(ant.id).draw(Stream::Rest, 0));
        ant.redraws = wait.is_none_or(|w| w > longest);
        self.tick + wait.unwrap_or(longest).min(longest)
    }

    /// The surface under her middle bead.
    fn foot(&self, p: &Pose) -> P { madd(p.middle.at, p.middle.up, -self.body.r) }
    /// Her presence where she is, up to now.
    fn count(&mut self, i: usize) {
        let p = self.ants[i].pose;
        let ticks = self.tick - std::mem::replace(&mut self.since[i], self.tick);
        self.marks.count(&self.store, self.foot(&p), p.middle.up, ticks);
    }

    /// The first phase, for one ant.
    fn decide(&self, of: usize, program: &impl Program, dabs: &mut Vec<Dab>) -> Intent {
        let none = dabs.len()..dabs.len();
        let mut ant = self.ants[of];
        let chance = self.chance(ant.id);
        let wish = if !ant.stays { program.walks(&ant, &self.params, &chance) } else {
            if ant.redraws { let next = self.rest(&mut ant, program); return Intent { of, ant, next, act: None, lay: [0.0; LAID], dabs: none }; }
            let which = program.rates(&ant).which(chance.draw(Stream::Event, 0));
            program.happens(&ant, which)
        };
        if wish.walk > 0.0 {
            let half_turn_or_so = || (std::f64::consts::PI * (0.5 + share(chance.draw(Stream::Blocked, 0)))) as f32;
            let (pose, went) = self.field.advance(&self.body, &ant.pose, wish.turn, wish.walk, half_turn_or_so);
            // By the distance she has gone: who only turned lays nothing.
            if went == Went::On && wish.lay != [0.0; LAID] { self.marks.strip(&self.field, self.foot(&ant.pose), self.foot(&pose), add(ant.pose.middle.up, pose.middle.up), dabs); }
            ant.pose = pose;
            ant.blocked = if went == Went::On { 0 } else { ant.blocked + 1 };
        }
        ant.stays = wish.stay;
        let next = if ant.stays { self.rest(&mut ant, program) } else { 0 };
        Intent { of, ant, next, act: wish.act, lay: wish.lay, dabs: none.start..dabs.len() }
    }
    /// One thread's share of the first phase.
    fn decide_part(&self, part: usize, parts: usize, program: &impl Program, out: &mut Part) {
        out.intents.clear();
        out.dabs.clear();
        let now = self.tick;
        let (from, to) = (self.ants.len() * part / parts, self.ants.len() * (part + 1) / parts);
        for of in from..to { if self.next[of] <= now { let i = self.decide(of, program, &mut out.dabs); out.intents.push(i); } }
    }

    /// The second phase: first everyone moves and lays her marks, then edits are made, both in
    /// the order of ids. Last comes what is due at the end of a tick.
    fn apply<'a>(&mut self, parts: impl Iterator<Item = &'a Part> + Clone, program: &impl Program) {
        for p in parts.clone() { for i in &p.intents {
            self.count(i.of);
            self.ants[i.of] = i.ant;
            self.next[i.of] = i.next;
            if !i.dabs.is_empty() { self.marks.lay(&self.store, &p.dabs[i.dabs.clone()], &i.lay, self.chance(i.ant.id).draw(Stream::Lay, 0)); }
        }}
        for p in parts { for i in &p.intents { if let Some(act) = i.act { self.act(i.of, act, program); } } }
        self.tick += 1;
        if self.marks.is_day(self.tick) { for i in 0..self.ants.len() { self.count(i); } }
        self.marks.on(self.seed, self.tick);
    }
    fn act(&mut self, of: usize, act: Act, program: &impl Program) {
        let ant = self.ants[of];
        assert_eq!(ant.load, act != Act::Dig, "she carries one pellet or none");
        let key = self.chance(ant.id).draw(Stream::EditTie, 0);
        let head = ant.pose.head;
        let point = |p: P| fine(p.map(|x| x as f64));
        // The surface nearest her head, and a little beyond it.
        let (d, slope) = self.field.at(head.at);
        let wall = point(madd(head.at, unit(slope), -(d + 0.05)));
        let plan = match act {
            Act::Dig => self.store.plan_dig(wall, key),
            Act::Drop => self.store.plan_drop(point(head.at), key, |v| self.is_clear(v)),
            Act::Fill => self.store.plan_fill(wall, point(head.at), key, |v| self.is_clear(v)),
        };
        let Ok(plan) = plan else { self.seen.refused += 1; return };
        let flips = self.store.carry_out(&plan).flips;
        self.field.update(&self.store, &flips, &mut self.work);
        let near = if flips.is_empty() { vec![] } else { self.near(&flips) };
        // The enclosure test (spec 01 step 14), by the same measure that ants walk by. `is_clear`
        // has kept most places near a body out, but distance is read between voxels: ground and
        // new spoil together can come out nearer than either.
        if act != Act::Dig && near.iter().any(|i| !self.still_fits(&self.ants[*i])) {
            let flips = self.store.undo(&plan).flips;
            self.field.update(&self.store, &flips, &mut self.work);
            self.seen.refused += 1;
            self.seen.taken_back += 1;
            return;
        }
        self.seen.done[act as usize] += 1;
        self.ants[of].load = act == Act::Dig;
        // Until now they were on the ground as it was.
        for i in &near { self.count(*i); }
        self.marks.changed(&self.store, &flips, (act == Act::Dig).then_some(self.marks.day(self.tick)));
        // Those who stand where the ground has changed: they fall if it is gone (spec 16 step 8),
        // and who stays draws again (spec 19 step 6a).
        for i in near {
            let mut a = self.ants[i];
            if self.field.is_adrift(&self.body, a.pose.middle.at) { a.pose = self.fallen(&a); self.seen.falls += 1; }
            if a.stays { self.next[i] = self.rest(&mut a, program); self.seen.disturbed += 1; }
            self.ants[i] = a;
        }
    }
    fn still_fits(&self, a: &Ant) -> bool {
        let room = beads(&a.pose).map(|b| self.field.at(b).0).fold(f32::MAX, f32::min);
        self.field.fits(&self.body, &Pose { room, ..a.pose })
    }
    fn middle(&self, v: Vox) -> P { let mm = self.store.shape.res.mm(); v.map(|c| ((c as f64 + 0.5) * mm) as f32) }
    /// Is a voxel outside every body (spec 01 step 14)?
    fn is_clear(&self, v: Vox) -> bool {
        let p = self.middle(v);
        let least = self.body.r + (self.store.shape.res.mm() / 2.0) as f32;
        self.ants.iter().all(|a| beads(&a.pose).all(|b| { let d = sub(b, p); dot(d, d) >= least * least }))
    }
    /// Whose body touches the ground that changed, in the order of their ids.
    fn near(&self, flips: &[Flip]) -> Vec<usize> {
        let mm = self.store.shape.res.mm() as f32;
        let at: Vec<P> = flips.iter().map(|f| self.middle(f.at)).collect();
        // Two voxels: between them is where a distance is read.
        let near = self.body.r + 2.0 * mm;
        // No bead is farther from her middle than her arm, and no flip far from the first.
        let far = self.body.arm + near + 4.0;
        (0..self.ants.len()).filter(|i| {
            let p = &self.ants[*i].pose;
            let m = sub(p.middle.at, at[0]);
            dot(m, m) <= far * far && beads(p).any(|b| at.iter().any(|q| { let d = sub(b, *q); dot(d, d) < near * near }))
        }).collect()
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
            for _ in 0..ticks { self.decide_part(0, 1, program, &mut mine); self.apply([&mine].into_iter(), program); each(self); }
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
                w.apply(all.iter().map(|p| &**p), program);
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
        for ((a, next), since) in self.ants.iter().zip(&self.next).zip(&self.since) {
            h.add(a.id as u64 | (a.load as u64) << 32 | (a.stays as u64) << 33 | (a.redraws as u64) << 34);
            h.add(*next);
            h.add(*since);
            h.add(a.blocked as u64);
            for s in [a.pose.middle, a.pose.head, a.pose.gaster] { for v in [s.at, s.way, s.up] { for x in v { h.number(x); } } }
        }
        h.value()
    }
    /// T-INV-04, T-INV-06 and T-INV-14: the ledger closes, no body is in the ground, and the
    /// marks add up.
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
fn beads(p: &Pose) -> impl Iterator<Item = P> { [p.middle.at, p.head.at, p.gaster.at].into_iter() }

/// A thread that fails would leave the others waiting for ever.
struct OrAbort;
impl Drop for OrAbort { fn drop(&mut self) { if std::thread::panicking() { std::process::abort(); } } }
