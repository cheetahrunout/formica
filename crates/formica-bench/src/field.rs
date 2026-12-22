//! The distance field as the engine will store it: 8x8x8 bricks of one signed byte per
//! voxel in eighths of a voxel, a table of 8x8x8 bricks per node, a dense table of nodes.
use crate::lanes::*;
use crate::nest::*;
use crate::real::*;

pub const NONE: u32 = u32::MAX;

pub struct Field {
    pub res: f64,
    /// Nodes along each axis.
    pub n: [usize; 3],
    pub top: Vec<u32>,
    pub node: Vec<u32>,
    pub pool: Vec<i8>,
}

/// `get_unchecked` with the check kept in debug builds, or everywhere with it switched off.
#[inline(always)]
fn at<X: Copy>(v: &[X], i: usize) -> X {
    #[cfg(feature = "checked")]
    { v[i] }
    #[cfg(not(feature = "checked"))]
    {
        debug_assert!(i < v.len());
        // Safety: every index is built from a table entry of this field and coordinates
        // that `Field::sample`'s caller keeps inside the world.
        unsafe { *v.get_unchecked(i) }
    }
}

impl Field {
    pub fn new(nest: &Nest, res: f64) -> Field {
        let inv = 1.0 / res;
        let n = WORLD.map(|w| (w * inv) as usize / 64);
        let mut f = Field { res, n, top: vec![NONE; n[0] * n[1] * n[2]], node: vec![], pool: vec![] };
        let band = 1.5f64.max(2.0 * res);
        let bs = 8.0 * res;
        for s in &nest.shapes {
            let (lo, hi) = s.bounds();
            let l = lo.map(|x| ((x - band) / bs).floor().max(0.0) as usize);
            let h = hi.map(|x| ((x + band) / bs).floor() as usize);
            for bz in l[2]..=h[2] { for by in l[1]..=h[1] { for bx in l[0]..=h[0] {
                if s.air([bx, by, bz].map(|b| (b as f64 + 0.5) * bs)) < -(band + bs * 0.87) { continue; }
                let o = f.brick_for_writing(bx, by, bz);
                for i in 0..512 {
                    let p = [bx * 8 + (i & 7), by * 8 + (i >> 3 & 7), bz * 8 + (i >> 6)].map(|v| (v as f64 + 0.5) * res);
                    let d = (s.air(p) * inv * 8.0).round().clamp(-127.0, 127.0) as i8;
                    f.pool[o + i] = f.pool[o + i].max(d);
                }
            }}}
        }
        f
    }
    fn brick_for_writing(&mut self, x: usize, y: usize, z: usize) -> usize {
        let t = (x >> 3) + self.n[0] * ((y >> 3) + self.n[1] * (z >> 3));
        if self.top[t] == NONE {
            self.top[t] = (self.node.len() / 512) as u32;
            self.node.resize(self.node.len() + 512, NONE);
        }
        let k = self.top[t] as usize * 512 + (x & 7) + 8 * (y & 7) + 64 * (z & 7);
        if self.node[k] == NONE {
            self.node[k] = (self.pool.len() / 512) as u32;
            self.pool.resize(self.pool.len() + 512, -127);
        }
        self.node[k] as usize * 512
    }
    pub fn void_cm3(&self) -> f64 {
        self.pool.iter().filter(|&&v| v > 0).count() as f64 * self.res.powi(3) / 1000.0
    }

    #[inline(always)]
    fn brick(&self, x: usize, y: usize, z: usize) -> u32 {
        let t = at(&self.top, (x >> 6) + self.n[0] * ((y >> 6) + self.n[1] * (z >> 6)));
        if t == NONE { return NONE; }
        at(&self.node, t as usize * 512 + (x >> 3 & 7) + 8 * (y >> 3 & 7) + 64 * (z >> 3 & 7))
    }
    #[inline(always)]
    fn voxel(&self, x: usize, y: usize, z: usize) -> i8 {
        let b = self.brick(x, y, z);
        if b == NONE { -127 } else { at(&self.pool, b as usize * 512 + (x & 7) + 8 * (y & 7) + 64 * (z & 7)) }
    }
    /// Distance to the wall in mm, positive in air, and its gradient (not a unit vector).
    #[inline(always)]
    pub fn sample<T: Real>(&self, p: V<T>, inv: T) -> (T, V<T>) {
        let half = T::of(0.5);
        let q = [p[0] * inv - half, p[1] * inv - half, p[2] * inv - half];
        let i = q.map(|x| x.whole());
        let [u, v, w] = [0, 1, 2].map(|k| q[k] - T::from_whole(i[k]));
        let [x, y, z] = i;
        let c: [i8; 8] = if (x & 7) < 7 && (y & 7) < 7 && (z & 7) < 7 {
            let b = self.brick(x, y, z);
            if b == NONE { return (T::of(-4.0), [T::of(0.0), T::of(0.0), T::of(1.0)]); }
            let o = b as usize * 512 + (x & 7) + 8 * (y & 7) + 64 * (z & 7);
            [0, 1, 8, 9, 64, 65, 72, 73].map(|k| at(&self.pool, o + k))
        } else {
            [0, 1, 2, 3, 4, 5, 6, 7].map(|k| self.voxel(x + (k & 1), y + (k >> 1 & 1), z + (k >> 2)))
        };
        let c = c.map(T::from_i8);
        let (ax, bx) = (c[1] - c[0], c[3] - c[2]);
        let (cx, dx) = (c[5] - c[4], c[7] - c[6]);
        let (x00, x10, x01, x11) = (c[0] + ax * u, c[2] + bx * u, c[4] + cx * u, c[6] + dx * u);
        let (dy0, dy1) = (x10 - x00, x11 - x01);
        let (y0, y1) = (x00 + dy0 * v, x01 + dy1 * v);
        let gx0 = ax + (bx - ax) * v;
        let gx1 = cx + (dx - cx) * v;
        let eighth = T::of(0.125 * self.res);
        ((y0 + (y1 - y0) * w) * eighth, [gx0 + (gx1 - gx0) * w, dy0 + (dy1 - dy0) * w, y1 - y0])
    }
    /// Four points at once, each lane bit for bit as `sample::<f32>` gives it.
    #[inline(always)]
    pub fn sample4(&self, p: V4, inv: F4) -> (F4, V4) {
        let half = F4::all(0.5);
        let q = p.map(|x| x * inv - half);
        let i = q.map(|x| x.whole());
        let [u, v, w] = [0, 1, 2].map(|k| q[k] - F4::from_whole(i[k]));
        let mut c = [[0i32; 4]; 8];
        let mut none = 0u32;
        for l in 0..4 {
            let [x, y, z] = i.map(|a| a[l] as usize);
            if (x & 7) < 7 && (y & 7) < 7 && (z & 7) < 7 {
                let b = self.brick(x, y, z);
                if b == NONE { none |= 1 << l; continue; }
                let o = b as usize * 512 + (x & 7) + 8 * (y & 7) + 64 * (z & 7);
                for (k, d) in [0, 1, 8, 9, 64, 65, 72, 73].into_iter().enumerate() { c[k][l] = at(&self.pool, o + d) as i32; }
            } else {
                for k in 0..8 { c[k][l] = self.voxel(x + (k & 1), y + (k >> 1 & 1), z + (k >> 2)) as i32; }
            }
        }
        let c = c.map(F4::from_whole);
        let (ax, bx) = (c[1] - c[0], c[3] - c[2]);
        let (cx, dx) = (c[5] - c[4], c[7] - c[6]);
        let (x00, x10, x01, x11) = (c[0] + ax * u, c[2] + bx * u, c[4] + cx * u, c[6] + dx * u);
        let (dy0, dy1) = (x10 - x00, x11 - x01);
        let (y0, y1) = (x00 + dy0 * v, x01 + dy1 * v);
        let gx0 = ax + (bx - ax) * v;
        let gx1 = cx + (dx - cx) * v;
        let d = (y0 + (y1 - y0) * w) * F4::all((0.125 * self.res) as f32);
        let g = [gx0 + (gx1 - gx0) * w, dy0 + (dy1 - dy0) * w, y1 - y0];
        if none == 0 { return (d, g); }
        let (mut d, mut g) = (d.get(), g.map(|x| x.get()));
        for l in 0..4 { if none >> l & 1 == 1 { d[l] = -4.0; g[0][l] = 0.0; g[1][l] = 0.0; g[2][l] = 1.0; } }
        (F4::of(d), g.map(F4::of))
    }
}
