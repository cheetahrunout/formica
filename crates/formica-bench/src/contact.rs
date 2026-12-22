//! Who is near her. Four ways to look it up; all find the same ants.
use crate::lanes::*;
use crate::real::*;

pub const LIST: u8 = 0; //   the study's: a chain of ants per hashed cell
pub const CELLS: u8 = 1; //  ants packed by cell, 27 cells looked up
pub const RUNS: u8 = 2; //   the same, with cells next to each other along x side by side in memory: 9 look-ups

#[derive(Clone, Copy)]
struct Near<T> { p: V<T>, a: V<T>, cell: [i32; 3], id: u32 }

#[derive(Clone)]
pub struct Contact<T> {
    size: T,
    mask: usize,
    head: Vec<u32>,
    next: Vec<u32>,
    near: Vec<Near<T>>,
    bucket: Vec<u32>,
}
impl<T: Real> Contact<T> {
    /// `reach`: the largest distance between two middles that a caller asks about.
    pub fn new(ants: usize, reach: f64) -> Self {
        let m = (4 * ants).next_power_of_two();
        let z = [T::of(0.0); 3];
        Contact { size: T::of(1.0 / reach), mask: m - 1, head: vec![0; m + 1], next: vec![0; ants],
                  near: vec![Near { p: z, a: z, cell: [0; 3], id: 0 }; ants], bucket: vec![0; ants] }
    }
    #[inline(always)] fn cell(&self, p: V<T>) -> [i32; 3] { p.map(|x| (x * self.size).whole() as i32) }
    #[inline(always)] fn hash<const C: u8>(&self, c: [i32; 3]) -> usize {
        let yz = c[1].wrapping_mul(19349663) ^ c[2].wrapping_mul(83492791);
        (if C == RUNS { (yz ^ (yz as u32 >> 15) as i32).wrapping_add(c[0]) } else { yz ^ c[0].wrapping_mul(73856093) }) as u32 as usize & self.mask
    }
    pub fn build<const C: u8>(&mut self, pos: &[V<T>], dir: &[V<T>], id: &[u32]) {
        self.head.fill(if C == LIST { u32::MAX } else { 0 });
        if C == LIST {
            for i in 0..pos.len() {
                let cell = self.cell(pos[i]);
                let h = self.hash::<C>(cell);
                self.near[i] = Near { p: pos[i], a: dir[i], cell, id: id[i] };
                self.next[i] = self.head[h];
                self.head[h] = i as u32;
            }
            return;
        }
        for i in 0..pos.len() {
            let h = self.hash::<C>(self.cell(pos[i]));
            self.bucket[i] = h as u32;
            self.head[h + 1] += 1;
        }
        for h in 0..=self.mask { self.head[h + 1] += self.head[h]; }
        for i in (0..pos.len()).rev() {
            let h = self.bucket[i] as usize + 1;
            self.head[h] -= 1;
            self.near[self.head[h] as usize] = Near { p: pos[i], a: dir[i], cell: self.cell(pos[i]), id: id[i] };
        }
        // head[h + 1] is now where cell h starts, and head[h + 2] where it ends.
    }
    #[inline(always)] fn run(&self, first: usize, last: usize) -> &[Near<T>] {
        let end = if last + 2 <= self.mask + 1 { self.head[last + 2] as usize } else { self.near.len() };
        &self.near[self.head[first + 1] as usize..end]
    }
    /// Calls `f` once for every ant in the 27 cells around `p`, in no useful order.
    #[inline(always)]
    pub fn around<const C: u8>(&self, p: V<T>, mut f: impl FnMut(V<T>, V<T>, u32)) {
        let c = self.cell(p);
        for z in c[2] - 1..=c[2] + 1 { for y in c[1] - 1..=c[1] + 1 {
            if C == RUNS {
                let h = self.hash::<C>([c[0] - 1, y, z]);
                let mut look = |r: &[Near<T>]| for n in r {
                    // Two cells can share a place in the table; the cell itself decides.
                    if n.cell[1] == y && n.cell[2] == z && (n.cell[0] - c[0]).abs() <= 1 { f(n.p, n.a, n.id); }
                };
                if h + 2 <= self.mask { look(self.run(h, h + 2)); } else {
                    for k in 0..3 { let h = (h + k) & self.mask; look(self.run(h, h)); }
                }
                continue;
            }
            for x in c[0] - 1..=c[0] + 1 {
                let h = self.hash::<C>([x, y, z]);
                if C == LIST {
                    let mut j = self.head[h];
                    while j != u32::MAX {
                        let n = &self.near[j as usize];
                        if n.cell == [x, y, z] { f(n.p, n.a, n.id); }
                        j = self.next[j as usize];
                    }
                } else {
                    for n in self.run(h, h) { if n.cell == [x, y, z] { f(n.p, n.a, n.id); } }
                }
            }
        }}
    }
}

/// The same runs of cells, with positions laid out for four at a time and only the ants
/// within reach handed on.
#[derive(Clone)]
pub struct Wide { size: f32, mask: usize, start: Vec<u32>, x: [Vec<f32>; 3], a: Vec<V<f32>>, id: Vec<u32>, bucket: Vec<u32> }
impl Wide {
    pub fn new(ants: usize, reach: f64) -> Wide {
        let m = (4 * ants).next_power_of_two();
        // Three spare at the end, far away, so that a group of four never reads past it.
        let far = || vec![-1e6; ants + 3];
        Wide { size: (1.0 / reach) as f32, mask: m - 1, start: vec![0; m + 4], x: [far(), far(), far()], a: vec![[0.0; 3]; ants], id: vec![0; ants], bucket: vec![0; ants] }
    }
    #[inline(always)] fn cell(&self, p: V<f32>) -> [i32; 3] { p.map(|x| (x * self.size) as i32) }
    #[inline(always)] fn row(&self, y: i32, z: i32) -> i32 {
        let h = y.wrapping_mul(19349663) ^ z.wrapping_mul(83492791);
        h ^ (h as u32 >> 15) as i32
    }
    pub fn build(&mut self, pos: &[V<f32>], dir: &[V<f32>], id: &[u32]) {
        self.start.fill(0);
        for i in 0..pos.len() {
            let c = self.cell(pos[i]);
            let h = self.row(c[1], c[2]).wrapping_add(c[0]) as u32 as usize & self.mask;
            self.bucket[i] = h as u32;
            self.start[h + 1] += 1;
        }
        for h in 0..self.start.len() - 1 { self.start[h + 1] += self.start[h]; }
        for i in (0..pos.len()).rev() {
            let h = self.bucket[i] as usize + 1;
            self.start[h] -= 1;
            let k = self.start[h] as usize;
            for d in 0..3 { self.x[d][k] = pos[i][d]; }
            self.a[k] = dir[i];
            self.id[k] = id[i];
        }
    }
    /// Calls `f` for every ant whose middle is less than `reach` from `p`.
    #[inline(always)]
    pub fn around(&self, p: V<f32>, reach: f32, mut f: impl FnMut(V<f32>, V<f32>, u32)) {
        let c = self.cell(p);
        let (q, r2) = (all4(p), F4::all(reach * reach));
        for z in c[2] - 1..=c[2] + 1 { for y in c[1] - 1..=c[1] + 1 {
            let h = self.row(y, z).wrapping_add(c[0] - 1) as u32 as usize & self.mask;
            // A run that goes round the end of the table is looked up in two parts.
            let parts = if h + 2 <= self.mask { [(h, h + 3), (0, 0)] } else { [(h, self.mask + 1), (0, h + 2 - self.mask)] };
            for (from, to) in parts {
                let (from, to) = (self.start[from + (to > 0) as usize] as usize, self.start[to + (to > 0) as usize] as usize);
                let mut k = from;
                while k < to {
                    let four = [0, 1, 2].map(|d| { let s = &self.x[d][k..k + 4]; F4::of([s[0], s[1], s[2], s[3]]) });
                    let d = [four[0] - q[0], four[1] - q[1], four[2] - q[2]];
                    let mut hit = dot4(d, d).less(r2).bits();
                    while hit != 0 {
                        let j = k + hit.trailing_zeros() as usize;
                        hit &= hit - 1;
                        if j >= to { break; }
                        let o = [0, 1, 2].map(|d| self.x[d][j]);
                        // Two rows can share a place in the table; the row itself decides.
                        let oc = self.cell(o);
                        if oc[1] == y && oc[2] == z { f(o, self.a[j], self.id[j]); }
                    }
                    k += 4;
                }
            }
        }}
    }
}

/// Squared distance between two straight pieces of half length `h` about `p` and `q`
/// (Ericson, Real-Time Collision Detection 5.1.9, for equal lengths and unit directions).
#[inline(always)]
pub fn pieces_apart2<T: Real>(p: V<T>, a: V<T>, q: V<T>, b: V<T>, h: T) -> T {
    let clamp = |x: T| if x > h { h } else if x < -h { -h } else { x };
    let r = sub(p, q);
    let (c, f, e) = (dot(a, r), dot(b, r), dot(a, b));
    let den = T::of(1.0) - e * e;
    let s = if den > T::of(1e-6) { clamp((e * f - c) / den) } else { T::of(0.0) };
    let t = clamp(e * s + f);
    let s = clamp(e * t - c);
    let d = sub(madd(r, a, s), mul(b, t));
    dot(d, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_three_find_the_same_ants() {
        let mut g = Rng::new(5);
        let n = 3000;
        let pos: Vec<V<f64>> = (0..n).map(|_| [g.r(1.0, 90.0), g.r(1.0, 60.0), g.r(1.0, 40.0)]).collect();
        let dir = vec![[1.0, 0.0, 0.0]; n];
        let id: Vec<u32> = (0..n as u32).collect();
        let r = 5.0;
        let truth: Vec<Vec<u32>> = pos.iter().map(|p| (0..n).filter(|&j| { let d = sub(pos[j], *p); dot(d, d) < r * r }).map(|j| j as u32).collect()).collect();
        fn found<const C: u8>(pos: &[V<f64>], dir: &[V<f64>], id: &[u32], r: f64) -> Vec<Vec<u32>> {
            let mut c = Contact::new(pos.len(), r);
            c.build::<C>(pos, dir, id);
            pos.iter().map(|p| {
                let mut v = vec![];
                c.around::<C>(*p, |q, _, j| { let d = sub(q, *p); if dot(d, d) < r * r { v.push(j); } });
                v.sort();
                v
            }).collect()
        }
        assert!(found::<LIST>(&pos, &dir, &id, r) == truth);
        assert!(found::<CELLS>(&pos, &dir, &id, r) == truth);
        assert!(found::<RUNS>(&pos, &dir, &id, r) == truth);
        let small: Vec<V<f32>> = pos.iter().map(|p| p.map(|x| x as f32)).collect();
        let mut w = Wide::new(n, r);
        w.build(&small, &vec![[1.0, 0.0, 0.0]; n], &id);
        for (i, p) in small.iter().enumerate() {
            let mut v = vec![];
            w.around(*p, r as f32, |_, _, j| v.push(j));
            v.sort();
            assert!(v == truth[i], "{i}");
        }
    }
    #[test]
    fn distance_between_pieces_against_brute_force() {
        let mut g = Rng::new(6);
        for _ in 0..400 {
            let mut v = || unit([g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0)]);
            let (a, b, q) = (v(), v(), mul(v(), 3.0));
            let h = 1.53;
            let mut best = f64::MAX;
            for i in 0..=200 { for j in 0..=200 {
                let d = sub(mul(a, h * (i as f64 / 100.0 - 1.0)), madd(q, b, h * (j as f64 / 100.0 - 1.0)));
                best = best.min(dot(d, d));
            }}
            let got = pieces_apart2([0.0; 3], a, q, b, h);
            assert!((got.sqrt() - best.sqrt()).abs() < 0.02, "{got} {best}");
        }
    }
}
