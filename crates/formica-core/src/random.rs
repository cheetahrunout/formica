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
}
/// Resting half the time, and a pellet moved every minute.
impl Default for AtRandom { fn default() -> AtRandom { AtRandom { stop: 0.1, leave: 0.1, dig: 0.05, drop: 0.05, hold: 0.2 } } }

impl Program for AtRandom {
    fn walks(&self, me: &Ant, _: &Senses, p: &Params, chance: &Chance) -> Wish {
        let turn = p.wander * TICK.sqrt() * normal(chance.draw(Stream::Wander, 0));
        let act = if me.load { chance.happens(self.drop, 1).then_some(Act::Drop) } else { chance.happens(self.dig, 1).then_some(Act::Dig) };
        let mut lay = [0.0; LAID];
        lay[Mark::Home as usize] = p.home_dep as f32;
        if me.load { lay[Mark::Trail as usize] = p.trail_base as f32; }
        Wish { turn: turn as f32, walk: (p.speed * TICK) as f32, act, stay: chance.happens(self.stop, 0), lay }
    }
    fn rates(&self, me: &Ant, senses: &Senses, _: &Params) -> Rates {
        let mut r = Rates::default();
        r.add(self.leave / (1.0 + self.hold * senses.touching().len() as f64));
        r.add(if me.load { self.drop } else { self.dig });
        r
    }
    fn happens(&self, me: &Ant, which: usize) -> Wish {
        match which { 0 => Wish::default(), _ => Wish { act: Some(if me.load { Act::Drop } else { Act::Dig }), stay: true, ..Wish::default() } }
    }
}

/// A block of soil 64 mm wide with the founding cavity in it, and this many ants, half of them
/// in the chamber and half on the ground.
pub fn small_world(res: crate::units::Res, ants: u32, seed: u64, threads: usize) -> World {
    // Two of these have no value yet (OPEN-DECISIONS X15). This is the middle of the range.
    let p = Params { home_evap: 2820.0, ..Params::default() };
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
