//! Who is near a place. Ants are kept by cells of `CELL` mm, each cell in blocks of eight that
//! are looked at four at a time. Only who moves is touched, so an ant at rest costs nothing
//! here either. The order within a cell depends on what has happened, so whoever asks sorts by
//! id before using what is found.
use crate::dir::*;
use crate::lanes::*;
use crate::store::Shape;
use crate::vec::*;

const CELL: f32 = 5.0;
const NONE: u32 = u32::MAX;
/// Set in the number of an ant who stays.
const STAYS: u32 = 1 << 31;

/// Her middle bead and her heading there: as much of a body as contact needs.
#[derive(Clone, Copy, Debug)]
pub struct Other { pub id: u32, pub stays: bool, pub at: P, pub way: P }

#[derive(Clone, Copy)]
struct Block { x: [[f32; 8]; 6], who: [u32; 8], n: u32, next: u32 }
type Cell = [u32; 512];

pub struct Near {
    /// Cells along each axis.
    n: [i32; 3],
    dir: Directory,
    /// The first block of each of 8x8x8 cells; only that one can have room.
    cells: Pool<Cell>,
    blocks: Pool<Block>,
    /// By id: the cell she is in, her block and her place in it.
    place: Vec<([i32; 3], u32, u32)>,
}
impl Near {
    pub fn new(shape: &Shape) -> Near {
        let n = shape.n.map(|n| (n as f64 * shape.res.mm() / CELL as f64).ceil() as i32);
        Near { n, dir: Directory::new(n, NONE), cells: Pool::default(), blocks: Pool::default(), place: vec![] }
    }
    #[inline(always)] fn cell(&self, p: P) -> [i32; 3] { [0, 1, 2].map(|k| ((p[k] / CELL) as i32).clamp(0, self.n[k] - 1)) }
    #[inline(always)] fn first(&self, c: [i32; 3]) -> u32 {
        match self.dir.at(c[0] as usize, c[1] as usize, c[2] as usize) { NONE => NONE, e => self.cells[e][(c[0] & 7 | (c[1] & 7) << 3 | (c[2] & 7) << 6) as usize] }
    }
    fn first_mut(&mut self, c: [i32; 3]) -> &mut u32 {
        let mut e = self.dir.at(c[0] as usize, c[1] as usize, c[2] as usize);
        if e == NONE { e = self.cells.take([NONE; 512]); self.dir.set(c.map(|c| c >> 3), e); }
        &mut self.cells[e][(c[0] & 7 | (c[1] & 7) << 3 | (c[2] & 7) << 6) as usize]
    }
    pub fn put(&mut self, o: Other) {
        let c = self.cell(o.at);
        let mut b = *self.first_mut(c);
        if b == NONE || self.blocks[b].n == 8 {
            b = self.blocks.take(Block { x: [[0.0; 8]; 6], who: [0; 8], n: 0, next: b });
            *self.first_mut(c) = b;
        }
        let k = self.blocks[b].n;
        self.blocks[b].n += 1;
        if self.place.len() <= o.id as usize { self.place.resize(o.id as usize + 1, ([0; 3], NONE, 0)); }
        assert!(self.place[o.id as usize].1 == NONE, "ant {} is here already", o.id);
        self.place[o.id as usize] = (c, b, k);
        self.write(b, k, o);
    }
    #[inline] fn write(&mut self, b: u32, k: u32, o: Other) {
        let (b, k) = (&mut self.blocks[b], k as usize);
        for d in 0..3 { b.x[d][k] = o.at[d]; b.x[d + 3][k] = o.way[d]; }
        b.who[k] = o.id | if o.stays { STAYS } else { 0 };
    }
    pub fn take(&mut self, id: u32) {
        let (c, b, k) = std::mem::replace(&mut self.place[id as usize], ([0; 3], NONE, 0));
        // The last of the first block goes where she was.
        let first = *self.first_mut(c);
        let last = self.blocks[first].n - 1;
        if (first, last) != (b, k) {
            let f = self.blocks[first];
            let to = &mut self.blocks[b];
            for d in 0..6 { to.x[d][k as usize] = f.x[d][last as usize]; }
            to.who[k as usize] = f.who[last as usize];
            let moved = &mut self.place[(f.who[last as usize] & !STAYS) as usize];
            (moved.1, moved.2) = (b, k);
        }
        self.blocks[first].n = last;
        if last == 0 { *self.first_mut(c) = self.blocks[first].next; self.blocks.give_back(first); }
    }
    /// She is somewhere else now, or stays, or no longer does.
    #[inline] pub fn shift(&mut self, o: Other) {
        let (c, b, k) = self.place[o.id as usize];
        if c == self.cell(o.at) { self.write(b, k, o); } else { self.take(o.id); self.put(o); }
    }
    /// Calls `f` for every ant whose middle is less than `reach` from `p`.
    #[inline(always)] pub fn around(&self, p: P, reach: f32, mut f: impl FnMut(Other)) {
        let (lo, hi) = (self.cell(p.map(|x| x - reach)), self.cell(p.map(|x| x + reach)));
        let (q, r2) = (all4(p), F4::all(reach * reach));
        let mut z = lo[2];
        while z <= hi[2] { let mut y = lo[1]; while y <= hi[1] { let mut x = lo[0]; while x <= hi[0] {
            let mut at = self.first([x, y, z]);
            while at != NONE {
                let b = &self.blocks[at];
                for from in [0, 4] {
                    if b.n as usize <= from { break; }
                    let four = [0, 1, 2].map(|d| F4::of([b.x[d][from], b.x[d][from + 1], b.x[d][from + 2], b.x[d][from + 3]]));
                    let d = [four[0] - q[0], four[1] - q[1], four[2] - q[2]];
                    let mut hit = dot4(d, d).less(r2).bits() & ((1u32 << (b.n as usize - from).min(4)) - 1);
                    while hit != 0 {
                        let k = from + hit.trailing_zeros() as usize;
                        hit &= hit - 1;
                        f(Other { id: b.who[k] & !STAYS, stays: b.who[k] & STAYS != 0, at: [b.x[0][k], b.x[1][k], b.x[2][k]], way: [b.x[3][k], b.x[4][k], b.x[5][k]] });
                    }
                }
                at = b.next;
            }
            x += 1;
        } y += 1; } z += 1; }
    }
}

/// The shortest line between two straight pieces of half length `h` about `p` and `q`: its
/// middle, and its length squared (Ericson, Real-Time Collision Detection 5.1.9, for equal
/// lengths and unit directions).
#[inline(always)] pub fn between(p: P, a: P, q: P, b: P, h: f32) -> (P, f32) {
    let clamp = |x: f32| if x > h { h } else if x < -h { -h } else { x };
    let r = sub(p, q);
    let (c, f, e) = (dot(a, r), dot(b, r), dot(a, b));
    let den = 1.0 - e * e;
    let s = if den > 1e-6 { clamp((e * f - c) / den) } else { 0.0 };
    let t = clamp(e * s + f);
    let s = clamp(e * t - c);
    let (x, y) = (madd(p, a, s), madd(q, b, t));
    let d = sub(x, y);
    (mul(add(x, y), 0.5), dot(d, d))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::*;
    use crate::units::Res;
    /// Against a look at everyone, while ants move, come and go.
    #[test]
    fn it_finds_who_is_there() {
        let shape = Shape::new(Res::Mm1, [96, 64], 40, 8, None);
        let mut n = Near::new(&shape);
        let mut all: Vec<Other> = vec![];
        let r = |k: u64, i: u32| share(draw(4, k, i, Stream::Event, 0)) as f32;
        let mut born = 0;
        for k in 0..6000u64 {
            let at = [r(k, 0) * 96.0, r(k, 1) * 64.0, r(k, 2) * 48.0];
            let way = unit([r(k, 3) - 0.5, r(k, 4) - 0.5, r(k, 5) - 0.5]);
            let which = (r(k, 6) * all.len() as f32) as usize;
            match (r(k, 7) * 4.0) as u32 {
                0 if all.len() > 300 => { let o = all.swap_remove(which); n.take(o.id); }
                // Many to a cell now and then, so that blocks fill up.
                0 | 1 => { let o = Other { id: born, stays: k % 3 == 0, at: if k % 5 < 3 { at.map(|x| x * 0.2) } else { at }, way }; born += 1; n.put(o); all.push(o); }
                _ if all.is_empty() => {}
                2 => { all[which].at = at; n.shift(all[which]); }
                _ => { all[which].at = add(all[which].at, mul(way, 0.3)); all[which].stays = !all[which].stays; n.shift(all[which]); }
            }
            if k % 20 != 0 { continue; }
            for reach in [1.0, 5.4, 9.0] {
                let mut got = vec![];
                n.around(at, reach, |o| got.push((o.id, o.stays, o.at, o.way)));
                let mut want: Vec<_> = all.iter().filter(|o| { let d = sub(o.at, at); dot(d, d) < reach * reach }).map(|o| (o.id, o.stays, o.at, o.way)).collect();
                got.sort_by_key(|x| x.0);
                want.sort_by_key(|x| x.0);
                assert_eq!(got, want);
            }
        }
        assert!(all.len() > 250);
        for o in &all { n.take(o.id); }
        assert_eq!(n.blocks.used(), 0);
    }
    #[test]
    fn the_shortest_line_against_brute_force() {
        let r = |k: u64, i: u32| 2.0 * share(draw(5, k, i, Stream::Event, 0)) as f32 - 1.0;
        for k in 0..400 {
            let v = |i: u32| unit([r(k, i), r(k, i + 1), r(k, i + 2)]);
            let (a, b, q, h) = (v(0), v(3), mul(v(6), 3.0), 1.53f32);
            let mut best = f32::MAX;
            for i in 0..=200 { for j in 0..=200 {
                let d = sub(mul(a, h * (i as f32 / 100.0 - 1.0)), madd(q, b, h * (j as f32 / 100.0 - 1.0)));
                best = best.min(dot(d, d));
            }}
            let (_, got) = between([0.0; 3], a, q, b, h);
            assert!((got.sqrt() - best.sqrt()).abs() < 0.02, "{got} {best}");
        }
    }
}
