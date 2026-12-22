//! The world phase 1 ends with: ants that walk, rest, dig and drop at random, and mark their way. It is no model of
//! an ant; it moves every part of the engine.
use crate::draw::*;
use crate::edit::Act;
use crate::marks::*;
use crate::params::Params;
use crate::rest::Rates;
use crate::senses::Senses;
use crate::world::*;

/// Rates per motion-second.
#[derive(Clone, Copy, Debug)]
pub struct AtRandom {
    pub stop: f64, pub leave: f64, pub dig: f64, pub drop: f64,
    /// Each nestmate in contact slows her leaving by this share of `leave`, as spec 19 step 4.
    pub hold: f64,
    /// Loose spoil she touches makes her drop sooner and pick up (spec 17 steps 3 and 5), at the
    /// measured rates times this.
    pub touch: f64,
    /// She turns by this much in a tick towards the antenna that finds most of the home-range mark. (At 0.05
    /// they all come together: in the nest of `nest_world` 53 touched each of them after half a minute.)
    pub follow: f64,
    /// How often she asks for the senses that are dear: the passages around her, whether the way
    /// ahead is full, and the ground at her head.
    pub ask: f64,
}
/// Resting half the time, and a pellet dug every minute.
impl Default for AtRandom { fn default() -> AtRandom { AtRandom { stop: 0.1, leave: 0.1, dig: 0.05, drop: Params::default().drop_rate_base, hold: 0.2, touch: 1.0, follow: 0.01, ask: 0.05 } } }
impl AtRandom {
    /// She only does what is said here.
    pub const NOTHING: AtRandom = AtRandom { stop: 0.0, leave: 0.0, dig: 0.0, drop: 0.0, hold: 0.0, touch: 0.0, follow: 0.0, ask: 0.0 };
    /// Gate 3.1: everything an ant does short of behaviour. All walk, and 5,000 dig 0.0035 pellets a tick, the average
    /// over the life of a mature nest (plan 3.3).
    pub const AWAKE: AtRandom = AtRandom { dig: 0.0035 * 60.0 / 5000.0, drop: 0.025, touch: 1.0, follow: 1e-6, ..AtRandom::NOTHING };
    /// Gate 3.1b: the same with half of them at rest, ten seconds at a time.
    pub const HALF: AtRandom = AtRandom { stop: 0.1, leave: 0.1, ..AtRandom::AWAKE };
    /// The rates of digging, dropping and picking up, if she touches so many pellets.
    fn acts(&self, me: &Ant, p: &Params, pellets: f64) -> [f64; 3] {
        let n = self.touch * pellets;
        if me.load { [0.0, self.drop + p.drop_rate_per_pellet * n, 0.0] } else { [self.dig, 0.0, p.pickup_rate_per_pellet * n] }
    }
    fn pellets(&self, senses: &Senses) -> f64 { if self.touch > 0.0 { senses.pellets() as f64 } else { 0.0 } }
}
const ACTS: [Act; 3] = [Act::Dig, Act::Drop, Act::Lift];

impl Program for AtRandom {
    fn walks(&self, me: &Ant, senses: &Senses, p: &Params, chance: &Chance) -> Wish {
        let mut turn = p.wander * TICK.sqrt() * normal(chance.draw(Stream::Wander, 0));
        if self.follow > 0.0 {
            let [left, ahead, right] = senses.antennae(p.sens_d).read(Mark::Home);
            if left > ahead && left > right { turn += self.follow; } else if right > ahead && right > left { turn -= self.follow; }
        }
        if chance.happens(self.ask, 4) {
            // What she makes of it is nonsense, but every bit of it shows in where she goes.
            turn += senses.ground().soil as f64 / 1e6 + senses.is_full_ahead(p.ahead_r) as u8 as f64;
            if senses.looks() { turn += senses.passages(p.junction_r).len() as f64 * 0.1; }
        }
        let most = self.acts(me, p, p.pellet_touch_max);
        let act = (0..3).find(|k| chance.happens_at(most[*k], 1 + *k as u32, || self.acts(me, p, self.pellets(senses))[*k])).map(|k| ACTS[k]);
        let mut lay = [0.0; LAID];
        lay[Mark::Home as usize] = p.home_dep as f32;
        if me.load { lay[Mark::Trail as usize] = p.trail_base as f32; }
        Wish { turn: turn as f32, walk: (p.speed * TICK) as f32, act, stay: chance.happens(self.stop, 0), lay }
    }
    fn rates(&self, me: &Ant, p: &Params) -> Rates {
        let mut r = Rates::default();
        // Fastest when nobody holds her.
        r.add_at_most(self.leave);
        self.acts(me, p, p.pellet_touch_max).into_iter().for_each(|x| if self.touch > 0.0 { r.add_at_most(x) } else { r.add(x) });
        r
    }
    fn rate(&self, me: &Ant, senses: &Senses, p: &Params, which: usize) -> f64 {
        match which { 0 => self.leave / (1.0 + if self.hold > 0.0 { self.hold * senses.touching().len() as f64 } else { 0.0 }), k => self.acts(me, p, self.pellets(senses))[k - 1] }
    }
    fn happens(&self, _: &Ant, which: usize) -> Wish {
        match which { 0 => Wish::default(), k => Wish { act: Some(ACTS[k - 1]), stay: true, ..Wish::default() } }
    }
}

/// A block of soil 64 mm wide with the founding cavity in it, and this many ants, half of them
/// in the chamber and half on the ground.
pub fn small_world(res: crate::units::Res, ants: u32, seed: u64, threads: usize) -> World { small_world_with(res, ants, seed, threads, Params::default()) }
pub fn small_world_with(res: crate::units::Res, ants: u32, seed: u64, threads: usize, p: Params) -> World {
    // Two of these have no value yet (OPEN-DECISIONS X15). This is the middle of the range.
    let p = Params { home_evap: 2820.0, ..p };
    let mut s = crate::store::Store::new(crate::store::Shape::new(res, [64, 64], 40, 16, None), p.spoil_bulk);
    let axis = crate::nest::founding(&mut s, &p);
    let mut w = World::new(s, p, seed, threads);
    for k in 0..ants {
        let at = |n: u64, wide: f64| (wide * (share(spread(seed ^ 0xA7, 2 * k as u64 + n)) - 0.5)) as f32;
        let (x, y) = (axis[0] as f32, axis[1] as f32);
        if w.add(if k % 2 == 0 { [x + at(0, 8.0), y + at(1, 8.0), 13.5] } else { [32.0 + at(0, 40.0), 32.0 + at(1, 40.0), 40.5] }).is_none() { continue; }
    }
    w
}

/// The nest of the voxel study for so many ants, and they in it as step 5.0's benchmark has them: six in ten in the
/// shallowest chambers, the others anywhere. `more` can change the ground before they come.
pub fn nest_world(res: crate::units::Res, ants: usize, seed: u64, threads: usize, p: Params, more: impl FnOnce(&mut crate::store::Store)) -> World {
    let p = Params { home_evap: 2820.0, ..p };
    let nest = crate::nest::Nest::new(ants, 1);
    let mut s = crate::store::Store::new(crate::store::Shape::new(res, [512, 512], 760, 24, None), p.spoil_bulk);
    nest.build(&mut s);
    more(&mut s);
    let c = [256.0, 256.0, 760.0];
    let mut w = World::new(s, p, seed, threads);
    let shallow = (nest.chambers.len() / 10).max(1).max(nest.chambers.len().min(10));
    let mut n = 0;
    let mut u = || { n += 1; share(spread(76 + seed, n)) };
    while w.ants().len() < ants {
        let p = if w.ants().len() * 10 < ants * 6 {
            let (c, s) = nest.chambers[(u() * shallow as f64) as usize];
            [c[0] + (u() - 0.5) * s[1], c[1] + (u() - 0.5) * s[1], c[2]]
        } else { nest.points[(u() * nest.points.len() as f64) as usize] };
        w.add([c[0] + p[0], c[1] + p[1], c[2] - p[2]].map(|x| x as f32));
    }
    w
}
