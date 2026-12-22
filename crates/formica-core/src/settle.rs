//! Loose spoil slides and falls until nothing can (spec 17 steps 8 to 12). It moves an element
//! at a time, the spoil of one voxel, and every move ends lower than it began, so it stops.
//! What may still move is on a waiting list, which is part of the saved state.
use crate::draw::spread;
use crate::edit::Flip;
use crate::hash::Hash;
use crate::store::*;
use std::collections::{BTreeMap, BTreeSet};

/// The world that spoil settles in: soil, and bodies that spoil keeps clear of.
pub trait Ground {
    fn store(&self) -> &Store;
    /// Who is where this voxel is, by id.
    fn in_way(&self, v: Vox, who: &mut Vec<u32>);
    /// May this one have moved since the last tick, or gone?
    fn has_moved(&self, who: u32) -> bool;
    /// Moves spoil down. If a body then has too little room nothing moves, and these are they.
    fn shift(&mut self, from: Vox, to: Vox) -> Result<Vec<Flip>, Vec<u32>>;
}

#[derive(Clone, Debug, Default)]
pub struct Settling {
    /// To be looked at: numbers of voxels, which go from the lowest up.
    look: BTreeSet<u64>,
    /// Looked at, and could move but for those in its way: these.
    held_up: BTreeMap<u64, Vec<u32>>,
    /// Voxels it looks along its own level, and the slope at which it slides.
    reach: i32,
    steep: f64,
}
/// What one tick did.
#[derive(Clone, Copy, Debug, Default)]
pub struct Settled { pub moves: u64, pub full: bool }

const WAYS: [[i32; 2]; 8] = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]];
#[inline] fn far(w: [i32; 2]) -> f64 { if w[0] != 0 && w[1] != 0 { std::f64::consts::SQRT_2 } else { 1.0 } }

impl Settling {
    /// `SETTLE_REACH` in mm, `SPOIL_REPOSE` in degrees.
    pub fn new(s: &Store, reach: f64, repose: f64) -> Settling {
        Settling { look: BTreeSet::new(), held_up: BTreeMap::new(), reach: ((reach / s.shape.res.mm()).floor() as i32).max(4), steep: libm::tan(repose.to_radians()) }
    }
    pub fn len(&self) -> usize { self.look.len() + self.held_up.len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    /// These places hold more or less than before, and of these some went from open to solid
    /// or back: what could move because of it is looked at.
    pub fn changed(&mut self, s: &Store, places: &[Vox], flips: &[Flip]) {
        let (look, held_up) = (&mut self.look, &mut self.held_up);
        let mut wake = |v: Vox| if s.shape.holds(v) && s.is_loose(v) { let n = s.number(v); held_up.remove(&n); look.insert(n); };
        for v in places { wake(*v); }
        for f in flips.iter().filter(|f| !f.solid) {
            let [x, y, z] = f.at;
            // Mostly there is none anywhere near.
            let (r, high) = (self.reach, (self.steep * self.reach as f64 * std::f64::consts::SQRT_2 + 1.5) as i32);
            if !s.has_spoil([x - r, y - r, z], [x + r, y + r, z + high]) { continue; }
            // What it carried.
            wake([x, y, z + 1]);
            // What may now go this way, or lands lower than before by going it. Its way is open at
            // its own level, so it is the first solid thing back along it; and to land here it
            // comes down through open space.
            let first = |from: Vox, w: [i32; 2]| (0..self.reach).map(|k| (k + 1, [from[0] - w[0] * k, from[1] - w[1] * k, from[2]])).find(|(_, v)| s.is_solid(*v));
            for up in 0..=high {
                if up > 0 && s.is_solid([x, y, z + up]) { break; }
                for w in WAYS {
                    let Some((k, v)) = first([x - w[0], y - w[1], z + up], w) else { continue };
                    // From higher up it could have gone before.
                    if up <= (self.steep * k as f64 * far(w) + 1.5) as i32 { wake(v); }
                }
            }
            // Or it no longer shuts an edge that a way passes.
            for w in &WAYS[4..] { for v in [[x - w[0], y, z], [x, y - w[1], z]] { if let Some((_, v)) = first(v, *w) { wake(v); } } }
        }
    }

    /// Where the spoil at a voxel goes, if anywhere; and who is in the way of its going.
    fn goes(&self, g: &impl Ground, v: Vox, key: u64, way: &mut Vec<u32>) -> Option<Vox> {
        way.clear();
        let s = g.store();
        let below = |v: Vox| [v[0], v[1], v[2] - 1];
        if !s.is_solid(below(v)) {
            let to = s.landing(below(v)).unwrap();
            g.in_way(to, way);
            return way.is_empty().then_some(to);
        }
        if !s.is_solid(v) { return None; }
        let mut best: Option<(i32, u64, Vox)> = None;
        for w in WAYS { for k in 1..=self.reach {
            let at = [v[0] + w[0] * k, v[1] + w[1] * k, v[2]];
            // Not between two voxels that meet at an edge.
            if s.is_solid(at) || w[0] != 0 && w[1] != 0 && s.is_solid([at[0] - w[0], at[1], at[2]]) && s.is_solid([at[0], at[1] - w[1], at[2]]) { break; }
            let to = s.landing(at).unwrap();
            if (v[2] - to[2]) as f64 <= self.steep * k as f64 * far(w) + 0.5 { continue; }
            let n = way.len();
            g.in_way(to, way);
            if way.len() > n { continue; }
            let this = (to[2], spread(key, s.number(to)), to);
            if best.is_none_or(|b| this < b) { best = Some(this); }
        }}
        best.map(|b| b.2)
    }

    /// One tick of it: always the lowest on the list next, until nothing on it can move or
    /// `most` moves are made. Then the rest waits for the next tick. (Passes over the list took
    /// seven times as many moves for a tower: each piece that slid out from under it brought all
    /// above it down by one voxel. From the top down a heap comes out 2 degrees too flat.)
    pub fn settle(&mut self, g: &mut impl Ground, most: u64, key: u64) -> Settled {
        let mut done = Settled::default();
        if !self.held_up.is_empty() {
            let look = &mut self.look;
            self.held_up.retain(|v, who| { let gone = who.iter().any(|w| g.has_moved(*w)); if gone { look.insert(*v); } !gone });
        }
        let mut way = vec![];
        while let Some(number) = self.look.pop_first() {
            if done.moves == most { self.look.insert(number); done.full = true; break; }
            let v = g.store().place(number);
            // It may have been carried off.
            if !g.store().is_loose(v) { continue; }
            match self.goes(g, v, spread(key, done.moves), &mut way) {
                Some(to) => match g.shift(v, to) {
                    Ok(flips) => { done.moves += 1; self.changed(g.store(), &[v, to], &flips); }
                    Err(who) => self.wait(number, who),
                },
                None if way.is_empty() => {}
                None => self.wait(number, std::mem::take(&mut way)),
            }
        }
        done
    }
    fn wait(&mut self, number: u64, mut who: Vec<u32>) {
        who.sort_unstable();
        who.dedup();
        self.held_up.insert(number, who);
    }

    pub fn hash(&self, h: &mut Hash) {
        h.add(self.look.len() as u64);
        for v in &self.look { h.add(*v); }
        h.add(self.held_up.len() as u64);
        for (v, who) in &self.held_up { h.add(*v); h.add(who.len() as u64); for w in who { h.add(*w as u64); } }
    }
    /// Is everything that could move on the list? Looks at every voxel: for tests.
    pub fn check(&self, g: &impl Ground) -> Result<(), String> {
        let (s, mut way) = (g.store(), vec![]);
        for b in s.spoil_bricks() { for k in 0..512 {
            let v = [b[0] * 8 + (k & 7), b[1] * 8 + (k >> 3 & 7), b[2] * 8 + (k >> 6)];
            if !s.is_loose(v) || self.look.contains(&s.number(v)) || self.held_up.contains_key(&s.number(v)) { continue; }
            let to = self.goes(g, v, 0, &mut way);
            if to.is_some() || !way.is_empty() { return Err(format!("spoil at {v:?} could go to {to:?} (in the way: {way:?}) and is not on the list")); }
        }}
        Ok(())
    }
}
