//! What is reachable through open space, for the observer: open volume, closures, entrances
//! (spec 07, 08 step 11). Whole bricks at a time. No rule may call it (the one rule: no ant
//! reads a colony total).
use crate::store::*;

/// Open voxels reached from the sky, by brick.
pub struct Reached {
    /// Bricks reached, in the order of their coordinates, with the voxels reached in each.
    pub bricks: Vec<(Vox, Bits)>,
    /// Open voxels below the undisturbed ground, reached and in all.
    pub below: u64,
    pub open_below: u64,
}

/// One step to the six neighbours within a brick, and what enters from the bricks around.
#[inline] fn spread_within(mut s: Bits, open: &Bits) -> Bits {
    const X0: u64 = 0x0101_0101_0101_0101;
    const X7: u64 = X0 << 7;
    loop {
        let mut more = 0;
        for z in 0..8 {
            let up = if z < 7 { s[z + 1] } else { 0 } | if z > 0 { s[z - 1] } else { 0 };
            let mut w = s[z] | up & open[z];
            // Along x and y until nothing changes; a layer settles in a few rounds.
            loop {
                let n = (w | (w & !X7) << 1 | (w & !X0) >> 1 | w << 8 | w >> 8) & open[z];
                if n == w { break; }
                w = n;
            }
            more |= w ^ s[z];
            s[z] = w;
        }
        if more == 0 { return s; }
    }
}
/// The voxels of a brick next to a set in the brick at `side` (0 to 5: x-, x+, y-, y+, z-, z+).
#[inline] fn enter(from: &Bits, side: usize) -> Bits {
    const X0: u64 = 0x0101_0101_0101_0101;
    match side {
        0 => from.map(|w| (w >> 7) & X0),
        1 => from.map(|w| (w & X0) << 7),
        2 => from.map(|w| w >> 56),
        3 => from.map(|w| w << 56),
        4 => { let mut b = [0; 8]; b[0] = from[7]; b }
        _ => { let mut b = [0; 8]; b[7] = from[0]; b }
    }
}
const SIDES: [Vox; 6] = [[-1, 0, 0], [1, 0, 0], [0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1]];
#[inline] fn beside(b: Vox, side: usize) -> Vox { [0, 1, 2].map(|k| b[k] + SIDES[side][k]) }

impl Store {
    /// Floods from the open air. Bricks nobody has changed are all air above the ground and
    /// all solid below it, so only changed bricks are looked at; the untouched air is one piece.
    pub fn reached_from_sky(&self) -> Reached {
        let list: Vec<Vox> = self.changed_bricks().collect();
        let ground = self.shape.level >> 3;
        let grid = self.brick_grid();
        // Where a brick is in the list, by its row in y and z; rows are runs along x.
        let row = |b: Vox| (b[2] as usize * grid[1] as usize) + b[1] as usize;
        let mut rows = vec![0u32; grid[1] as usize * grid[2] as usize + 1];
        for b in &list { rows[row(*b) + 1] += 1; }
        for i in 1..rows.len() { rows[i] += rows[i - 1]; }
        let find = |b: Vox| -> Option<usize> {
            if (0..3).any(|k| b[k] < 0 || b[k] >= grid[k]) { return None; }
            let (from, to) = (rows[row(b)] as usize, rows[row(b) + 1] as usize);
            list[from..to].binary_search_by_key(&b[0], |c| c[0]).ok().map(|i| from + i)
        };
        let open: Vec<Bits> = list.iter().map(|b| self.solid_bits(*b).map(|w| !w)).collect();
        let mut got = vec![[0u64; 8]; list.len()];
        let mut queued = vec![false; list.len()];
        let mut todo = vec![];
        // The sky: untouched air next to a changed brick.
        for (i, b) in list.iter().enumerate() {
            for side in 0..6 {
                let n = beside(*b, side);
                if n[2] >= ground && (0..3).all(|k| n[k] >= 0 && n[k] < grid[k]) && find(n).is_none() {
                    let e = enter(&[!0; 8], side);
                    for z in 0..8 { got[i][z] |= e[z] & open[i][z]; }
                }
            }
            if got[i] != [0; 8] { queued[i] = true; todo.push(i as u32); }
        }
        while let Some(i) = todo.pop() {
            let i = i as usize;
            queued[i] = false;
            got[i] = spread_within(got[i], &open[i]);
            let from = got[i];
            for side in 0..6 {
                let Some(j) = find(beside(list[i], side)) else { continue };
                // Seen from the neighbour, this brick lies on the other side.
                let e = enter(&from, side ^ 1);
                let mut new = false;
                for z in 0..8 { let w = e[z] & open[j][z] & !got[j][z]; new |= w != 0; got[j][z] |= w; }
                if new && !queued[j] { queued[j] = true; todo.push(j as u32); }
            }
        }
        let count = |x: &Vec<Bits>| list.iter().zip(x).filter(|(b, _)| b[2] < ground).map(|(_, w)| w.iter().map(|w| w.count_ones() as u64).sum::<u64>()).sum();
        let (below, open_below) = (count(&got), count(&open));
        Reached { bricks: list.into_iter().zip(got).collect(), below, open_below }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::spread;
    use crate::units::Res;

    /// Against a flood voxel by voxel, on ground riddled with random holes.
    #[test]
    fn agrees_with_a_plain_flood() {
        for (seed, share) in [(1u64, 30), (2, 45), (3, 60)] {
            let shape = Shape::new(Res::Half, [16, 16], 12, 8, None);
            let mut s = Store::new(shape, 1.0);
            let n = shape.n;
            let all: Vec<Vox> = (0..n[2]).flat_map(|z| (0..n[1]).flat_map(move |y| (0..n[0]).map(move |x| [x, y, z]))).collect();
            for (i, v) in all.iter().enumerate() {
                let r = spread(seed, i as u64) % 100;
                if v[2] < shape.level { if r < share { s.put(*v, Held::NONE); } } else if r < 20 && v[2] < shape.level + 5 { s.put(*v, Held::only(Material::Spoil, s.full(Material::Spoil))); }
            }
            let at = |v: Vox| ((v[2] * n[1] + v[1]) * n[0] + v[0]) as usize;
            let mut seen = vec![false; all.len()];
            let mut todo = vec![[0, 0, n[2] - 1]];
            seen[at(todo[0])] = true;
            while let Some(v) = todo.pop() {
                for d in SIDES { let w = [0, 1, 2].map(|k| v[k] + d[k]); if !s.is_solid(w) && !seen[at(w)] { seen[at(w)] = true; todo.push(w); } }
            }
            let r = s.reached_from_sky();
            let below = all.iter().filter(|v| v[2] < shape.level && seen[at(**v)]).count() as u64;
            assert_eq!(r.below, below);
            assert!(below > 0 && r.open_below > below, "{below} of {}", r.open_below);
            for (b, w) in &r.bricks { for i in 0..512 {
                let v = [b[0] * 8 + (i & 7), b[1] * 8 + (i >> 3 & 7), b[2] * 8 + (i >> 6)];
                if shape.holds(v) { assert_eq!(w[(i >> 6) as usize] >> (i & 63) & 1 == 1, seen[at(v)]); }
            }}
        }
    }
}
