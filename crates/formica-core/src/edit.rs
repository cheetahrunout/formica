//! The one way the ground changes after the world is built (spec 01 steps 13 and 13a, 17
//! steps 1, 2 and 9, 08 steps 3 and 7; plan 3.3, *Edits*). A rule asks for a plan, looks at the
//! places it would touch, and carries it out or leaves it. Every edit moves exactly one
//! pellet of units, the places nearest its point first, ties by a keyed draw.
use crate::draw::spread;
use crate::store::*;
use crate::store::Material::*;
use crate::topo::open_parts;
use crate::units::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act { Dig, Drop, Fill, Lift }
impl Act {
    /// Does it end with a pellet in her mandibles, or without the one she had?
    pub const fn takes(self) -> bool { match self { Act::Dig | Act::Lift => true, Act::Drop | Act::Fill => false } }
}

/// Why an edit does not happen. The ant keeps what she holds, or stays empty.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refused {
    /// Less than a pellet of diggable soil within reach.
    TooLittleSoil,
    /// The places within reach do not hold a whole pellet.
    TooLittleRoom,
    /// Someone or something is where the fill would go.
    InTheWay,
}

/// Which places an edit takes from or adds to, and how many units at each, in order.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Plan { pub act: Act, pub places: Vec<(Vox, u32)> }

/// A voxel that went from open to solid or back.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Flip {
    pub at: Vox,
    pub solid: bool,
    /// Turned solid where the open space around it hangs together only through it: a
    /// closure may have begun here (spec 08 step 11). The observer finds out.
    pub may_close: bool,
}

/// What an edit did.
#[derive(Clone, Default, Debug)]
pub struct Done {
    pub flips: Vec<Flip>,
    /// It dug at the floor or a side of the world (spec 01 step 18).
    pub at_edge: bool,
    /// It put something solid at the top of the air: the run must end with an error (spec 01
    /// step 17).
    pub at_top: bool,
}

/// Distance and draw, then the place: the order of every edit.
type Near = Reverse<(i64, u64, Vox)>;

/// The voxels within reach of a point, and what has been noted about each.
struct Local { from: Vox, side: i32, point: Fine, reach2: i64, note: Vec<u8> }
const SEEN: u8 = 1; //   reached through open space, or queued
const MADE: u8 = 2; //   solid once this plan is carried out
impl Local {
    fn new(s: &Store, point: Fine) -> Local {
        let r = REACH * s.shape.res.per_mm() as i64 / FINE + 2;
        let c = s.shape.res.voxel(point);
        let side = 2 * r as i32 + 1;
        Local { from: c.map(|x| x - r as i32), side, point, reach2: REACH * REACH, note: vec![0; (side * side * side) as usize] }
    }
    #[inline] fn index(&self, v: Vox) -> Option<usize> {
        let d = [0, 1, 2].map(|k| v[k] - self.from[k]);
        d.iter().all(|&x| x >= 0 && x < self.side).then(|| ((d[2] * self.side + d[1]) * self.side + d[0]) as usize)
    }
    #[inline] fn has(&self, v: Vox, what: u8) -> bool { self.index(v).is_some_and(|i| self.note[i] & what != 0) }
    #[inline] fn mark(&mut self, v: Vox, what: u8) { if let Some(i) = self.index(v) { self.note[i] |= what; } }
    #[inline] fn distance2(&self, s: &Store, v: Vox) -> i64 {
        let m = s.shape.res.middle(v);
        (0..3).map(|k| (m[k] - self.point[k]).pow(2)).sum()
    }
    /// Places reached from `start` through open voxels that share faces, within reach; among
    /// them solid ones that touch the open space, which a loose pile not yet full is.
    fn flood(&mut self, s: &Store, start: Vox) -> Vec<Vox> {
        let mut found = vec![start];
        self.mark(start, SEEN);
        let mut i = 0;
        while i < found.len() {
            let v = found[i];
            i += 1;
            if s.is_solid(v) { continue; }
            for w in faces(v) {
                if self.has(w, SEEN) || !s.shape.holds(w) || self.distance2(s, w) > self.reach2 { continue; }
                self.mark(w, SEEN);
                found.push(w);
            }
        }
        found
    }
}
#[inline] fn faces(v: Vox) -> [Vox; 6] {
    let [x, y, z] = v;
    [[x - 1, y, z], [x + 1, y, z], [x, y - 1, z], [x, y + 1, z], [x, y, z - 1], [x, y, z + 1]]
}
#[inline] fn tie(key: u64, v: Vox) -> u64 { spread(key, v[0] as u64 | (v[1] as u64) << 21 | (v[2] as u64) << 42) }

impl Store {
    /// One pellet of the diggable soil nearest a point: soil, spoil, fill, and crumbs of them.
    pub fn plan_dig(&self, at: Fine, key: u64) -> Result<Plan, Refused> {
        let res = self.shape.res;
        // The nearest pellet is mostly within 0.7 mm; look farther only if it is not.
        for reach in [REACH / 2, REACH] {
            let (lo, hi) = (res.voxel(at.map(|x| x - reach)), res.voxel(at.map(|x| x + reach)));
            let mut near: Vec<(i64, u64, Vox)> = vec![];
            for z in lo[2]..=hi[2] { for y in lo[1]..=hi[1] { for x in lo[0]..=hi[0] {
                let v = [x, y, z];
                let m = res.middle(v);
                let d = (0..3).map(|k| (m[k] - at[k]).pow(2)).sum();
                if d <= reach * reach && self.shape.holds(v) && self.held(v) != Held::NONE { near.push((d, tie(key, v), v)); }
            }}}
            near.sort_unstable();
            let mut left = PELLET;
            let mut places = vec![];
            for (_, _, v) in near {
                let u = self.held(v).units().min(left);
                places.push((v, u));
                left -= u;
                if left == 0 { return Ok(Plan { act: Act::Dig, places }); }
            }
        }
        Err(Refused::TooLittleSoil)
    }

    /// The first place below a point that rests on something solid; none if the point itself
    /// is in the ground.
    pub fn landing(&self, from: Vox) -> Option<Vox> {
        if self.is_solid(from) { return None; }
        let mut v = from;
        while !self.is_solid([v[0], v[1], v[2] - 1]) { v[2] -= 1; }
        Some(v)
    }

    /// A pellet let go at a point falls straight down and lies as loose spoil in the nearest
    /// places that rest on something, are reached through open space, and are `clear` of every
    /// body and item. What it has already filled carries the next.
    pub fn plan_drop(&self, from: Fine, key: u64, clear: impl Fn(Vox) -> bool) -> Result<Plan, Refused> {
        let land = self.landing(self.shape.res.voxel(from)).ok_or(Refused::TooLittleRoom)?;
        let point = [from[0], from[1], self.shape.res.middle(land)[2]];
        let mut l = Local::new(self, point);
        let mut near: BinaryHeap<Near> = BinaryHeap::new();
        let room = |v: Vox| self.room(v, Spoil);
        let below = |v: Vox| [v[0], v[1], v[2] - 1];
        for v in l.flood(self, land) {
            if self.is_solid(below(v)) && room(v) > 0 && clear(v) { near.push(Reverse((l.distance2(self, v), tie(key, v), v))); }
        }
        let mut left = PELLET;
        let mut places = vec![];
        while let Some(Reverse((_, _, v))) = near.pop() {
            let u = room(v).min(left);
            places.push((v, u));
            left -= u;
            if left == 0 { return Ok(Plan { act: Act::Drop, places }); }
            // Full now, so the place above it can be used, if it could not be before.
            let up = [v[0], v[1], v[2] + 1];
            if !self.is_solid(v) && l.has(up, SEEN) && room(up) > 0 && clear(up) { near.push(Reverse((l.distance2(self, up), tie(key, up), up))); }
        }
        Err(Refused::TooLittleRoom)
    }

    /// A pellet pressed against the surface at a point by an ant whose head is at `from`: the
    /// open places nearest the point that share a face with something solid, reached from her
    /// head through open space. If a body or an item is in one of them the fill does not happen.
    pub fn plan_fill(&self, at: Fine, from: Fine, key: u64, clear: impl Fn(Vox) -> bool) -> Result<Plan, Refused> {
        let mut l = Local::new(self, at);
        let start = self.shape.res.voxel(from);
        if self.is_solid(start) || l.distance2(self, start) > l.reach2 { return Err(Refused::TooLittleRoom); }
        let room = |v: Vox| self.room(v, Fill);
        let mut near: BinaryHeap<Near> = BinaryHeap::new();
        let mut waiting = vec![];
        for v in l.flood(self, start) {
            if room(v) == 0 { continue; }
            if faces(v).into_iter().any(|w| self.is_solid(w)) { near.push(Reverse((l.distance2(self, v), tie(key, v), v))); } else { waiting.push(v); }
        }
        // `MADE` here: may be used once a neighbour is filled.
        for v in waiting { l.mark(v, MADE); }
        let mut left = PELLET;
        let mut places = vec![];
        while let Some(Reverse((_, _, v))) = near.pop() {
            if !clear(v) { return Err(Refused::InTheWay); }
            let u = room(v).min(left);
            places.push((v, u));
            left -= u;
            if left == 0 { return Ok(Plan { act: Act::Fill, places }); }
            for w in faces(v) {
                if l.has(w, MADE) { let i = l.index(w).unwrap(); l.note[i] &= !MADE; near.push(Reverse((l.distance2(self, w), tie(key, w), w))); }
            }
        }
        Err(Refused::TooLittleRoom)
    }

    /// A pellet of the loose spoil an ant can touch from here (spec 17 step 3): the nearest
    /// first, reached through open space, and what lies under it once that is gone.
    pub fn plan_lift(&self, from: Fine, key: u64) -> Result<Plan, Refused> {
        let mut l = Local::new(self, from);
        let start = self.shape.res.voxel(from);
        if self.is_solid(start) { return Err(Refused::TooLittleSoil); }
        let mut near: BinaryHeap<Near> = BinaryHeap::new();
        for v in l.flood(self, start) { if self.is_loose(v) { near.push(Reverse((l.distance2(self, v), tie(key, v), v))); } }
        let mut left = PELLET;
        let mut places = vec![];
        while let Some(Reverse((_, _, v))) = near.pop() {
            let mut h = self.held(v);
            let u = h.spoil.min(left);
            places.push((v, u));
            left -= u;
            if left == 0 { return Ok(Plan { act: Act::Lift, places }); }
            h.spoil = 0;
            if !self.is_solid(v) || self.makes_solid(h) { continue; }
            for w in faces(v) {
                if l.has(w, SEEN) || !self.shape.holds(w) || l.distance2(self, w) > l.reach2 { continue; }
                l.mark(w, SEEN);
                if self.is_loose(w) { near.push(Reverse((l.distance2(self, w), tie(key, w), w))); }
            }
        }
        Err(Refused::TooLittleSoil)
    }

    /// Carries a plan out, on the world it was made for.
    pub fn carry_out(&mut self, plan: &Plan) -> Done {
        let mut done = Done::default();
        for &(v, units) in &plan.places {
            let mut h = self.held(v);
            match plan.act {
                Act::Dig => {
                    let got = h.take(units);
                    assert_eq!(got, units, "the plan is not for this world");
                    self.change(v, h, &mut done);
                    done.at_edge |= v[2] == 0 || (0..2).any(|k| v[k] == 0 || v[k] == self.shape.n[k] - 1);
                }
                Act::Lift => { assert!(h.spoil >= units, "the plan is not for this world"); h.spoil -= units; self.change(v, h, &mut done); }
                Act::Drop => { h.spoil += units; self.change(v, h, &mut done); }
                Act::Fill => { h.fill += units; self.change(v, h, &mut done); }
            }
        }
        self.carry(if plan.act.takes() { PELLET as i64 } else { -(PELLET as i64) });
        done
    }

    /// Takes back a drop or a fill that was the last thing to happen to these places.
    pub(crate) fn undo(&mut self, plan: &Plan) -> Done {
        let mut done = Done::default();
        for &(v, units) in plan.places.iter().rev() {
            let mut h = self.held(v);
            match plan.act { Act::Drop => h.spoil -= units, Act::Fill => h.fill -= units, Act::Dig | Act::Lift => unreachable!("to take soil away encloses nobody") }
            self.change(v, h, &mut done);
        }
        self.carry(PELLET as i64);
        done
    }

    /// Loose spoil from one voxel to a lower one, as much as fits (spec 17 step 9); and how much.
    pub fn shift(&mut self, from: Vox, to: Vox) -> (Done, u32) {
        assert!(to[2] < from[2], "spoil only goes down");
        let u = self.held(from).spoil.min(self.room(to, Spoil));
        assert!(u > 0, "nothing goes from {from:?} to {to:?}");
        (self.pass(from, to, u), u)
    }
    /// Takes that back, if it was the last thing to happen to these places.
    pub(crate) fn unshift(&mut self, from: Vox, to: Vox, units: u32) -> Done { self.pass(to, from, units) }
    fn pass(&mut self, from: Vox, to: Vox, units: u32) -> Done {
        let (mut a, mut b) = (self.held(from), self.held(to));
        a.spoil -= units;
        b.spoil += units;
        let mut done = Done::default();
        self.change(from, a, &mut done);
        self.change(to, b, &mut done);
        done
    }

    fn change(&mut self, v: Vox, h: Held, done: &mut Done) {
        let around = self.around(v);
        if self.put(v, h) {
            let solid = self.is_solid(v);
            done.flips.push(Flip { at: v, solid, may_close: solid && open_parts(around) > 1 });
            done.at_top |= solid && v[2] == self.shape.n[2] - 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(res: Res, bulk: f64) -> Store { Store::new(Shape::new(res, [32, 32], 16, 16, None), bulk) }
    fn open_box(s: &mut Store, lo: [f64; 3], hi: [f64; 3]) {
        crate::nest::open(s, lo, hi, |p| (0..3).all(|k| p[k] > lo[k] && p[k] < hi[k]));
    }

    /// Gate 1.5a: a hundred thousand edits of all four kinds, and not one unit astray.
    #[test]
    fn the_ledger_closes_at_1_mm() { ledger(Res::Mm1, 1.0) }
    #[test]
    fn the_ledger_closes_at_1_mm_loose() { ledger(Res::Mm1, 1.3) }
    #[test]
    fn the_ledger_closes_at_half_a_mm() { ledger(Res::Half, 1.0) }
    #[test]
    fn the_ledger_closes_at_half_a_mm_loose() { ledger(Res::Half, 1.3) }
    #[test]
    fn the_ledger_closes_at_a_quarter() { ledger(Res::Quarter, 1.0) }
    #[test]
    fn the_ledger_closes_at_a_quarter_loose() { ledger(Res::Quarter, 1.3) }
    fn ledger(res: Res, bulk: f64) {
        let mut s = world(res, bulk);
        let mut held = 0i64;
        let mut did = [0u32; 4];
        let mut k = 0u64;
        while did.iter().sum::<u32>() < 100_000 {
            k += 1;
            assert!(k < 3_000_000, "{did:?}");
            let r = |j: u64, a: f64, b: f64| a + (b - a) * (spread(j, k) >> 11) as f64 / (1u64 << 53) as f64;
            let p = fine([r(1, 8.0, 24.0), r(2, 8.0, 24.0), r(3, 8.0, 19.0)]);
            // Enough in hand that all of them keep happening: at 1 mm a place half full is
            // solid, and with few pellets out the world silts up.
            let plan = match (spread(4, k) % 4, held) { (0, 0..4000) => s.plan_dig(p, k), (1, 1..) => s.plan_drop(p, k, |_| true), (2, 1..) => s.plan_fill(p, [p[0], p[1], p[2] + 700], k, |_| true), (3, 0..4000) => s.plan_lift(p, k), _ => continue };
            let Ok(plan) = plan else { continue };
            assert_eq!(plan.places.iter().map(|p| p.1).sum::<u32>(), PELLET);
            if plan.act == Act::Lift { assert!(plan.places.iter().all(|(v, u)| s.is_loose(*v) && s.held(*v).spoil >= *u)); }
            held += if plan.act.takes() { 1 } else { -1 };
            did[plan.act as usize] += 1;
            s.carry_out(&plan);
            assert_eq!(s.stock().sum(), 0);
            assert_eq!(s.stock().carried, held * PELLET as i64);
            if k % 20_000 == 0 { assert_eq!(s.recount(held as u32), s.stock()); }
        }
        assert_eq!(s.recount(held as u32), s.stock(), "{res:?} {bulk}");
        println!("{did:?} at {res:?}");
        assert!(did.iter().all(|&n| n > 5_000), "{did:?} at {res:?}");
    }
    /// At 1 mm a pellet is a quarter of a voxel: pressed back where it was dug, it mends the wall.
    #[test]
    fn a_pellet_put_back_mends_the_wall() {
        let mut s = world(Res::Mm1, 1.0);
        let (at, head) = (fine([16.4, 16.4, 15.9]), fine([16.4, 16.4, 16.4]));
        for (n, solid) in [(1, true), (2, true), (3, false)] {
            let p = s.plan_dig(at, n).unwrap();
            assert_eq!(p.places, [([16, 16, 15], PELLET)]);
            s.carry_out(&p);
            assert_eq!(s.is_solid([16, 16, 15]), solid);
        }
        for n in 4..7 { let p = s.plan_fill(at, head, n, |_| true).unwrap(); s.carry_out(&p); }
        assert_eq!(s.held([16, 16, 15]), Held { soil: PELLET, spoil: 0, fill: 3 * PELLET });
        assert_eq!((s.material([16, 16, 15]), s.is_solid([16, 16, 16])), (Some(Fill), false));
    }
    #[test]
    fn a_dig_takes_the_nearest_and_leaves_glass() {
        let s = world(Res::Quarter, 1.0);
        let p = s.plan_dig(fine([16.0, 16.0, 16.0]), 1).unwrap();
        assert_eq!(p.places.len(), 16);
        let far = p.places.iter().map(|(v, _)| { let m = Res::Quarter.middle(*v); (0..3).map(|k| (m[k] - 16 * FINE).pow(2)).sum::<i64>() }).max().unwrap();
        assert!((far as f64).sqrt() / 1024.0 < 0.6);
        let slab = Store::new(Shape::new(Res::Quarter, [32, 32], 16, 16, Some(5)), 1.0);
        assert_eq!(slab.plan_dig(fine([16.0, 5.0, 10.0]), 1), Err(Refused::TooLittleSoil));
        assert!(slab.plan_dig(fine([16.0, 13.5, 10.0]), 1).unwrap().places.iter().all(|(v, _)| slab.material(*v) == Some(Soil)));
    }
    /// A pellet put down beside a thin wall stays on its own side of it.
    #[test]
    fn nothing_goes_through_a_wall() {
        for res in [Res::Half, Res::Quarter] {
            let mut s = world(res, 1.0);
            open_box(&mut s, [8.0, 8.0, 8.0], [10.0, 9.0, 10.0]);
            open_box(&mut s, [8.0, 9.5, 8.0], [10.0, 11.0, 10.0]);
            let wall = 9 * res.per_mm();
            let mut n = 0;
            for k in 0..40 {
                let x = 8.1 + (k % 10) as f64 * 0.2;
                let p = if k % 2 == 0 { s.plan_drop(fine([x, 8.9, 9.8]), k, |_| true) } else { s.plan_fill(fine([x, 9.0, 9.0]), fine([x, 8.5, 9.0]), k, |_| true) };
                let Ok(p) = p else { continue };
                assert!(p.places.iter().all(|(v, _)| v[1] < wall), "{:?} at {res:?}", p.act);
                s.carry_out(&p);
                n += 1;
            }
            assert!(n > 5, "{n}");
        }
    }
    /// She picks up loose spoil and nothing else, on her side of a wall, the nearest first and
    /// what lies under it next.
    #[test]
    fn she_picks_up_the_loose_spoil_she_can_reach() {
        for res in Res::ALL { for bulk in [1.0, 1.3] {
            let mut s = world(res, bulk);
            open_box(&mut s, [8.0, 8.0, 8.0], [11.0, 9.0, 12.0]);
            open_box(&mut s, [8.0, 10.0, 8.0], [11.0, 11.0, 12.0]);
            let (here, there) = (fine([9.4, 8.5, 8.6]), fine([9.4, 10.5, 11.5]));
            assert_eq!(s.plan_lift(here, 1), Err(Refused::TooLittleSoil), "soil is not loose");
            for k in 0..4 { let p = s.plan_drop(there, k, |_| true).unwrap(); s.carry_out(&p); }
            assert_eq!(s.plan_lift(here, 1), Err(Refused::TooLittleSoil), "{res:?}: through a wall");
            // Four times, and then there is none.
            for k in 0..4 {
                let before = s.stock();
                // Her head is just above the pile.
                let from = res.middle(s.landing(res.voxel(there)).unwrap());
                let p = s.plan_lift(from, k).unwrap_or_else(|e| panic!("{res:?} {bulk}: {e:?} after {k}"));
                let far = |v: Vox| { let m = res.middle(v); (0..3).map(|i| (m[i] - from[i]).pow(2)).sum::<i64>() };
                assert!(p.places.iter().all(|(v, u)| s.held(*v).spoil >= *u && far(*v) <= REACH * REACH));
                s.carry_out(&p);
                assert_eq!((s.stock().spoil, s.stock().carried), (before.spoil - PELLET as i64, before.carried + PELLET as i64));
            }
            assert_eq!((s.plan_lift(here, 9), s.plan_lift(fine([9.4, 10.5, 8.6]), 9), s.stock().spoil), (Err(Refused::TooLittleSoil), Err(Refused::TooLittleSoil), 0));
        }}
    }
    #[test]
    fn a_dropped_pellet_rests_on_something_and_keeps_clear_of_bodies() {
        let mut s = world(Res::Quarter, 1.3);
        let body = |v: Vox| (v[0] - 64).pow(2) + (v[1] - 64).pow(2) > 9;
        for k in 0..60 {
            let Ok(p) = s.plan_drop(fine([16.0, 16.0, 20.0]), k, body) else { continue };
            assert!(p.places.iter().all(|(v, _)| body(*v)));
            s.carry_out(&p);
        }
        let n = s.shape.n;
        let mut spoil = 0;
        for z in 0..n[2] { for y in 0..n[1] { for x in 0..n[0] { if s.material([x, y, z]) == Some(Spoil) { spoil += 1; assert!(s.is_solid([x, y, z - 1])); } } } }
        assert!(spoil > 100, "{spoil}");
    }
    #[test]
    fn plugging_a_tunnel_is_flagged() {
        for res in Res::ALL {
            let mut s = world(res, 1.0);
            open_box(&mut s, [4.0, 10.0, 8.0], [28.0, 12.0, 10.0]);
            let mut flagged = 0;
            for k in 0..200 {
                let (y, z) = (10.0 + (k % 9) as f64 / 4.0, 8.0 + (k % 7) as f64 / 3.0);
                let Ok(p) = s.plan_fill(fine([16.0, y, z]), fine([16.0, y.clamp(10.1, 11.9), z.clamp(8.1, 9.9)]), k, |_| true) else { continue };
                flagged += s.carry_out(&p).flips.iter().filter(|f| f.may_close).count();
            }
            let shut = (0..2 * res.per_mm()).all(|y| (0..2 * res.per_mm()).all(|z| (12 * res.per_mm()..20 * res.per_mm()).any(|x| s.is_solid([x, 10 * res.per_mm() + y, 8 * res.per_mm() + z]))));
            assert!(shut && flagged > 0, "{shut} {flagged} at {res:?}");
        }
    }
    /// Put back pellet by pellet, a dug tunnel can be shut at every resolution and bulk: the
    /// crumbs its digging left do not keep it open.
    #[test]
    fn a_dug_tunnel_can_be_plugged() {
        for res in Res::ALL { for bulk in [1.0, 1.3] {
            let mut s = world(res, bulk);
            let k = res.per_mm();
            let inside = |v: Vox| { let m = res.middle(v).map(|x| x as f64 / FINE as f64); m[0] > 6.0 && m[0] < 26.0 && (m[1] - 16.0).powi(2) + (m[2] - 8.0).powi(2) < 2.25 };
            let block: Vec<Vox> = (4 * k..28 * k).flat_map(|x| (12 * k..20 * k).flat_map(move |y| (4 * k..12 * k).map(move |z| [x, y, z]))).collect();
            let mut dug = 0;
            for v in block.iter().filter(|v| inside(**v)) { while s.is_solid(*v) { dug += 1; let p = s.plan_dig(res.middle(*v), dug).unwrap(); s.carry_out(&p); } }
            // Is there a way from one end to the other? Holes smaller than a pellet may stay.
            let through = |s: &Store| {
                let mut seen = std::collections::BTreeSet::from([[8 * k, 16 * k, 8 * k]]);
                let mut todo: Vec<Vox> = seen.iter().copied().collect();
                while let Some(v) = todo.pop() {
                    if v[0] == 24 * k { return true; }
                    for w in faces(v) { if !s.is_solid(w) && seen.insert(w) { todo.push(w); } }
                }
                false
            };
            assert!(through(&s));
            let mut put = 0;
            for i in 0..4000 {
                if i % 9 == 0 && !through(&s) { break; }
                let at = fine([15.0 + (i % 9) as f64 * 0.25, 16.0 + ((i / 9 % 7) as f64 - 3.0) * 0.45, 8.0 + ((i / 63 % 7) as f64 - 3.0) * 0.45]);
                if let Ok(p) = s.plan_fill(at, at, i, |_| true) { s.carry_out(&p); put += 1; }
            }
            assert!(!through(&s), "{res:?} at bulk {bulk}: {put} pellets put back of {dug}");
            assert_eq!(s.recount(dug as u32 - put), s.stock());
        }}
    }
    #[test]
    fn loose_spoil_slides_down_only() {
        let mut s = world(Res::Mm1, 1.3);
        let p = s.plan_drop(fine([16.5, 16.5, 17.0]), 1, |_| true).unwrap();
        s.carry_out(&p);
        s.put([20, 20, 15], Held::NONE);
        let before = s.stock();
        let at = p.places[0].0;
        s.shift(at, [20, 20, 15]);
        assert_eq!((s.held(at), s.held([20, 20, 15])), (Held::NONE, Held::only(Spoil, PELLET)));
        assert_eq!(s.stock(), before);
    }
}
