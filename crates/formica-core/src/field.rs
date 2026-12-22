//! Distance to the nearest surface, as ants read it (plan 3.1 and 3.2; spec 16 step 1). One
//! signed byte per voxel, in eighths of a voxel: positive in the open, negative in solid,
//! zero on the face between. Exact out to a band, and there it stops growing.
//!
//! It is worked out from the solid bits alone and never saved. A brick is stored only where
//! the ground nearby is not as it was; elsewhere the distance is that to flat ground.
use crate::dir::*;
use crate::edit::Flip;
use crate::lanes::*;
use crate::store::*;
use crate::vec::*;

/// The brick is as over undisturbed ground.
const PLAIN: u32 = u32::MAX;
/// Nobody has asked for it yet (only in a field made on demand).
const UNKNOWN: u32 = u32::MAX - 1;
type Values = [i8; 512];

#[derive(Clone)]
pub struct Field {
    pub shape: Shape,
    /// Voxels to the mm, as a factor.
    inv: f32,
    /// An eighth of a voxel, in mm.
    eighth: f32,
    /// The last place that can be read, in voxels along each axis.
    last: P,
    /// How far distances are exact, in voxels between middles.
    band: usize,
    on_demand: bool,
    dir: Directory,
    bricks: Pool<Values>,
    /// Over undisturbed ground, by height.
    plain: Vec<i8>,
    /// Stored value by squared distance, all alike past the band.
    value: Vec<i8>,
}

impl Field {
    /// The field all workers read, filled in wherever it is not plain. `band` in mm.
    pub fn new(s: &Store, band: f64, threads: usize) -> Field {
        let mut f = Field::empty(s, band, false);
        // Only changed bricks and those within the band of them can differ from the plain.
        const ASKED: u32 = u32::MAX - 2;
        let far = f.band.div_ceil(8) as i32;
        let side = 2 * far + 1;
        let grid = s.brick_grid();
        for b in s.changed_bricks() {
            for k in 0..side * side * side {
                let c = [b[0] + k % side - far, b[1] + k / side % side - far, b[2] + k / side / side - far];
                if (0..3).all(|k| c[k] >= 0 && c[k] < grid[k]) { f.dir.set(c, ASKED); }
            }
        }
        let asked: Vec<Vox> = f.dir.set_bricks().collect();
        let share = asked.len().div_ceil(threads.max(1)).max(1);
        let made: Vec<Vec<Option<Values>>> = std::thread::scope(|t| {
            let f = &f;
            let make = move |c: &[Vox]| -> Vec<Option<Values>> { let mut w = Work::default(); c.iter().map(|b| f.brick(s, *b, &mut w)).collect() };
            // The first share is done here: with one thread none is started, and a browser has none.
            let mut shares = asked.chunks(share);
            let mine = shares.next();
            let others: Vec<_> = shares.map(|c| t.spawn(move || make(c))).collect();
            mine.map(make).into_iter().chain(others.into_iter().map(|p| p.join().unwrap())).collect()
        });
        for (b, v) in asked.into_iter().zip(made.into_iter().flatten()) {
            let e = match v { Some(v) => f.bricks.take(v), None => PLAIN };
            f.dir.set(b, e);
        }
        f
    }
    /// A field that is filled in where `ensure` asks: a wide band for the few who need one.
    pub fn on_demand(s: &Store, band: f64) -> Field { Field::empty(s, band, true) }

    fn empty(s: &Store, band: f64, on_demand: bool) -> Field {
        let shape = s.shape;
        let mm = shape.res.mm();
        // From middle to middle is half a voxel more than from middle to face.
        let r = ((band / mm + 0.5).ceil() as usize).max(3);
        assert!(r <= 15, "a band of {band} mm at {mm}");
        let value: Vec<i8> = (0..256).map(|n: usize| (((n.min(r * r + 1) as f64).sqrt() - 0.5) * 8.0).round() as i8).collect();
        let at = |d: i32| value[((d * d) as usize).min(255)];
        let plain = (0..shape.n[2]).map(|z| { let up = z - shape.level; if up >= 0 { at(up.min(99) + 1) } else { -at(up.max(-99)) } }).collect();
        Field { shape, inv: shape.res.per_mm() as f32, eighth: (0.125 * mm) as f32, last: shape.n.map(|n| n as f32 - 1.01), band: r, on_demand,
                dir: Directory::new(shape.n, if on_demand { UNKNOWN } else { PLAIN }), bricks: Pool::default(), plain, value }
    }

    /// One brick from the bits, unless it is plain.
    fn brick(&self, s: &Store, b: Vox, w: &mut Work) -> Option<Values> {
        let lo = b.map(|c| c * 8);
        self.work_out(s, lo, [8; 3], w);
        let v: Values = w.out[..512].try_into().unwrap();
        (v != self.plain_brick(b)).then_some(v)
    }
    fn plain_brick(&self, b: Vox) -> Values {
        let mut v = [0; 512];
        for (z, l) in v.chunks_mut(64).enumerate() { l.fill(self.plain.get(b[2] as usize * 8 + z).copied().unwrap_or(0)); }
        v
    }

    /// The exact values of a box of voxels into `w.out`, x fastest: a distance transform in
    /// three passes (Felzenszwalb & Huttenlocher 2012), the first on whole rows of bits.
    fn work_out(&self, s: &Store, lo: Vox, size: [usize; 3], w: &mut Work) {
        let r = self.band;
        let [nx, ny, nz] = size;
        let (ey, ez) = (ny + 2 * r, nz + 2 * r);
        assert!(nx + 2 * r <= 64, "too wide a box: {size:?}");
        let from = lo.map(|x| x - r as i32);
        // Solid bits, one word for each row along x of the box and the band around it.
        w.rows.clear();
        w.rows.resize(ey * ez, 0);
        let to = [from[0] + (nx + 2 * r) as i32 - 1, from[1] + ey as i32 - 1, from[2] + ez as i32 - 1];
        for bz in from[2] >> 3..=to[2] >> 3 { for by in from[1] >> 3..=to[1] >> 3 { for bx in from[0] >> 3..=to[0] >> 3 {
            let bits = s.bits_or_ground([bx, by, bz]);
            let shift = bx * 8 - from[0];
            for z in (bz * 8).max(from[2])..=(bz * 8 + 7).min(to[2]) { for y in (by * 8).max(from[1])..=(by * 8 + 7).min(to[1]) {
                let row = bits[(z & 7) as usize] >> (8 * (y & 7)) & 0xFF;
                w.rows[(z - from[2]) as usize * ey + (y - from[1]) as usize] |= if shift >= 0 { row << shift } else { row >> -shift };
            }}
        }}}
        let ex = nx + 2 * r;
        let full = !0 >> (64 - ex);
        for solid in [true, false] {
            // The squared distance to the nearest of them along x.
            w.b.resize(nx * ey * ez, 0);
            for (row, out) in w.rows.iter().zip(w.b.chunks_exact_mut(nx)) {
                let not = if solid { !*row & full } else { *row };
                // Most rows are all of one kind.
                if not == 0 || not == full { out.fill(if not == 0 { 0 } else { 255 }); continue; }
                // A byte for each bit: 0 where there is a voxel of the kind, 255 where not.
                let mut bytes = [0; 64];
                for x in (0..ex).step_by(8) { bytes[x..x + 8].copy_from_slice(&BYTES[(not >> x & 0xFF) as usize]); }
                sweep(&bytes, out, nx, 1, 1, 1, 1, r);
            }
            // Then with y, then with z.
            w.a.resize(nx * ny * ez, 0);
            sweep(&w.b, &mut w.a, nx, ny, ez, ey, nx, r);
            let to = if solid { &mut w.to_solid } else { &mut w.to_air };
            to.resize(nx * ny * nz, 0);
            sweep(&w.a, to, nx * ny, nz, 1, ez, nx * ny, r);
        }
        // Every voxel is one or the other, so one of its two distances is 0.
        w.out.clear();
        w.out.extend(w.to_solid.iter().zip(&w.to_air).map(|(s, a)| { let v = self.value[(s | a) as usize]; if *s == 0 { -v } else { v } }));
    }

    /// Brings the field up to date after an edit: exactly what working it out afresh gives.
    pub fn update(&mut self, s: &Store, flips: &[Flip], w: &mut Work) {
        let Some(first) = flips.first() else { return };
        let (mut lo, mut hi) = (first.at, first.at);
        for f in flips { for k in 0..3 { lo[k] = lo[k].min(f.at[k]); hi[k] = hi[k].max(f.at[k]); } }
        let r = self.band as i32;
        for k in 0..3 { lo[k] = (lo[k] - r).max(0); hi[k] = (hi[k] + r).min(self.shape.n[k] - 1); }
        // `sweep` does 16 along x as fast as one.
        hi[0] = hi[0].max(lo[0] + 15).min(self.shape.n[0] - 1);
        lo[0] = lo[0].min(hi[0] - 15).max(0);
        self.renew(s, lo, hi, w);
    }
    fn renew(&mut self, s: &Store, lo: Vox, hi: Vox, w: &mut Work) {
        let most = 64 - 2 * self.band as i32;
        if let Some(k) = (0..3).find(|&k| hi[k] - lo[k] >= most) {
            let (mut a, mut b) = (hi, lo);
            a[k] = (lo[k] + hi[k]) / 2;
            b[k] = a[k] + 1;
            self.renew(s, lo, a, w);
            return self.renew(s, b, hi, w);
        }
        let size = [0, 1, 2].map(|k| (hi[k] - lo[k] + 1) as usize);
        self.work_out(s, lo, size, w);
        for bz in lo[2] >> 3..=hi[2] >> 3 { for by in lo[1] >> 3..=hi[1] >> 3 { for bx in lo[0] >> 3..=hi[0] >> 3 {
            let b = [bx, by, bz];
            let e = self.dir.brick(b);
            if e == UNKNOWN { continue; }
            let plain = self.plain_brick(b);
            let mut v = if e == PLAIN { plain } else { self.bricks[e] };
            let (x0, x1) = ((bx * 8).max(lo[0]), (bx * 8 + 7).min(hi[0]));
            for z in (bz * 8).max(lo[2])..=(bz * 8 + 7).min(hi[2]) { for y in (by * 8).max(lo[1])..=(by * 8 + 7).min(hi[1]) {
                let from = ((z - lo[2]) as usize * size[1] + (y - lo[1]) as usize) * size[0] + (x0 - lo[0]) as usize;
                let to = ((z & 7) << 6 | (y & 7) << 3 | (x0 & 7)) as usize;
                let n = (x1 - x0 + 1) as usize;
                v[to..to + n].copy_from_slice(&w.out[from..from + n]);
            }}
            match (e == PLAIN, v == plain) {
                (true, true) => {}
                (true, false) => { let e = self.bricks.take(v); self.dir.set(b, e); }
                (false, true) => { self.bricks.give_back(e); self.dir.set(b, PLAIN); }
                (false, false) => self.bricks[e] = v,
            }
        }}}
    }
    /// Fills in what is missing within `reach` mm of a place.
    pub fn ensure(&mut self, s: &Store, p: P, reach: f32, w: &mut Work) {
        debug_assert!(self.on_demand);
        let grid = s.brick_grid();
        let at = |x: f32, k: usize| ((x * self.inv).floor() as i32 >> 3).clamp(0, grid[k] - 1);
        let (lo, hi) = ([0, 1, 2].map(|k| at(p[k] - reach, k)), [0, 1, 2].map(|k| at(p[k] + reach, k)));
        for z in lo[2]..=hi[2] { for y in lo[1]..=hi[1] { for x in lo[0]..=hi[0] {
            let b = [x, y, z];
            if self.dir.brick(b) != UNKNOWN { continue; }
            let e = match self.brick(s, b, w) { Some(v) => self.bricks.take(v), None => PLAIN };
            self.dir.set(b, e);
        }}}
    }

    #[inline(always)] fn voxel(&self, x: usize, y: usize, z: usize) -> i8 {
        match self.dir.at(x, y, z) {
            PLAIN => self.plain[z],
            e => { debug_assert!(e != UNKNOWN); self.bricks[e][x & 7 | (y & 7) << 3 | (z & 7) << 6] }
        }
    }
    /// The eight values around a place: x fastest, then y, then z.
    #[inline(always)] fn corners(&self, [x, y, z]: [usize; 3]) -> [i8; 8] {
        if x & 7 == 7 || y & 7 == 7 || z & 7 == 7 { return [0, 1, 2, 3, 4, 5, 6, 7].map(|k| self.voxel(x + (k & 1), y + (k >> 1 & 1), z + (k >> 2))); }
        match self.dir.at(x, y, z) {
            PLAIN => { let (a, b) = (self.plain[z], self.plain[z + 1]); [a, a, a, a, b, b, b, b] }
            e => {
                debug_assert!(e != UNKNOWN);
                let (v, o) = (&self.bricks[e], x & 7 | (y & 7) << 3 | (z & 7) << 6);
                [0, 1, 8, 9, 64, 65, 72, 73].map(|k| v[(o + k) & 511])
            }
        }
    }
    /// Distance to the nearest surface in mm, positive in the open, and the slope of it (not
    /// a unit vector). Beyond the world's edge what is at the edge goes on.
    #[inline(always)] pub fn at(&self, p: P) -> (f32, P) {
        let q = [0, 1, 2].map(|k| { let x = p[k] * self.inv - 0.5; let x = if 0.0 < x { x } else { 0.0 }; if x < self.last[k] { x } else { self.last[k] } });
        let i = q.map(|x| x as i32);
        let [u, v, w] = [0, 1, 2].map(|k| q[k] - i[k] as f32);
        let c = self.corners(i.map(|x| x as usize)).map(|x| x as f32);
        let (ax, bx) = (c[1] - c[0], c[3] - c[2]);
        let (cx, dx) = (c[5] - c[4], c[7] - c[6]);
        let (x00, x10, x01, x11) = (c[0] + ax * u, c[2] + bx * u, c[4] + cx * u, c[6] + dx * u);
        let (dy0, dy1) = (x10 - x00, x11 - x01);
        let (y0, y1) = (x00 + dy0 * v, x01 + dy1 * v);
        let gx0 = ax + (bx - ax) * v;
        let gx1 = cx + (dx - cx) * v;
        ((y0 + (y1 - y0) * w) * self.eighth, [gx0 + (gx1 - gx0) * w, dy0 + (dy1 - dy0) * w, y1 - y0])
    }
    /// Four places at once, each bit for bit as `at` gives it.
    #[inline(always)] pub fn at4(&self, p: P4) -> (F4, P4) {
        let (zero, half, inv) = (F4::all(0.0), F4::all(0.5), F4::all(self.inv));
        let q = [0, 1, 2].map(|k| { let x = p[k] * inv - half; let x = zero.less(x).pick(x, zero); let l = F4::all(self.last[k]); x.less(l).pick(x, l) });
        let i = q.map(|x| x.whole());
        let [u, v, w] = [0, 1, 2].map(|k| q[k] - F4::from_whole(i[k]));
        let mut c = [[0i32; 4]; 8];
        for l in 0..4 { for (k, x) in self.corners(i.map(|a| a[l] as usize)).into_iter().enumerate() { c[k][l] = x as i32; } }
        let c = c.map(F4::from_whole);
        let (ax, bx) = (c[1] - c[0], c[3] - c[2]);
        let (cx, dx) = (c[5] - c[4], c[7] - c[6]);
        let (x00, x10, x01, x11) = (c[0] + ax * u, c[2] + bx * u, c[4] + cx * u, c[6] + dx * u);
        let (dy0, dy1) = (x10 - x00, x11 - x01);
        let (y0, y1) = (x00 + dy0 * v, x01 + dy1 * v);
        let gx0 = ax + (bx - ax) * v;
        let gx1 = cx + (dx - cx) * v;
        ((y0 + (y1 - y0) * w) * F4::all(self.eighth), [gx0 + (gx1 - gx0) * w, dy0 + (dy1 - dy0) * w, y1 - y0])
    }
    pub fn bytes(&self) -> usize { self.dir.bytes() + self.bricks.bytes() + self.plain.len() }
    pub fn stored(&self) -> usize { self.bricks.used() }
}

/// The bits of a byte as eight bytes, 0 or 255.
static BYTES: [[u8; 8]; 256] = {
    let mut t = [[0; 8]; 256];
    let mut k = 0;
    while k < 2048 { if k / 8 >> (k % 8) & 1 == 1 { t[k / 8][k % 8] = 255; } k += 1; }
    t
};
/// For each place the least of `from` along one axis plus the square of how far off it is.
/// `wide` values lie side by side along the axes already done; there are `n` places along
/// this one, `band` more on either side in `from`, and `many` such blocks of `all` rows.
#[inline(always)] fn sweep(from: &[u8], to: &mut [u8], wide: usize, n: usize, many: usize, all: usize, stride: usize, band: usize) {
    // The number of places looked at is known when compiled, which takes 40% off the time.
    macro_rules! by_band { ($($band:literal)*) => { match band { $($band => rows::<{ 2 * $band + 1 }>(from, to, wide, n, many, all, stride),)* _ => unreachable!("a band of {band}") } } }
    by_band!(3 4 5 6 7 8 9 10 11 12 13 14 15)
}
fn rows<const D: usize>(from: &[u8], to: &mut [u8], wide: usize, n: usize, many: usize, all: usize, stride: usize) {
    for m in 0..many { for i in 0..n {
        let from = &from[(m * all + i) * stride..][..(D - 1) * stride + wide];
        let out = &mut to[(m * n + i) * wide..][..wide];
        // Rows are short: in blocks of a fixed size, or the compiler makes no use of vectors.
        if wide >= 16 { blocks::<16, D>(from, out, stride) } else if wide >= 8 { blocks::<8, D>(from, out, stride) } else { blocks::<1, D>(from, out, stride) }
    }}
}
#[inline(always)] fn blocks<const N: usize, const D: usize>(from: &[u8], out: &mut [u8], stride: usize) {
    let wide = out.len();
    for x in (0..wide).step_by(N) {
        // The last block lies over the one before it if the row is not a whole number of them.
        let x = x.min(wide - N);
        let mut least = [255u8; N];
        for d in 0..D {
            let far = (d.abs_diff(D / 2) * d.abs_diff(D / 2)) as u8;
            let row: &[u8; N] = from[d * stride + x..][..N].try_into().unwrap();
            for k in 0..N { least[k] = least[k].min(row[k].saturating_add(far)); }
        }
        out[x..x + N].copy_from_slice(&least);
    }
}

/// Room to work in, kept from one edit to the next.
#[derive(Default)]
pub struct Work { rows: Vec<u64>, a: Vec<u8>, b: Vec<u8>, to_solid: Vec<u8>, to_air: Vec<u8>, out: Vec<i8> }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::spread;
    use crate::units::*;

    /// Every stored value against a search over all voxels around.
    #[test]
    fn exact_in_the_band() {
        for (res, band) in [(Res::Mm1, 1.2), (Res::Half, 1.2), (Res::Quarter, 1.2), (Res::Quarter, 2.4)] {
            let (s, f) = riddled(res, band);
            let r = f.band as i32;
            let n = s.shape.n;
            for k in 0..3000u64 {
                let v = [0, 1, 2].map(|j| (spread(j as u64 + 9, k) % n[j] as u64) as i32);
                let me = s.is_solid(v);
                let mut best = r * r + 1;
                for z in -r..=r { for y in -r..=r { for x in -r..=r {
                    let w = [v[0] + x, v[1] + y, v[2] + z];
                    let solid = if s.shape.holds(w) { s.is_solid(w) } else { w[2] < s.shape.level };
                    if solid != me { best = best.min(x * x + y * y + z * z); }
                }}}
                let want = ((best as f64).sqrt() - 0.5) * 8.0;
                assert_eq!(f.voxel(v[0] as usize, v[1] as usize, v[2] as usize) as f64, if me { -want.round() } else { want.round() }, "{v:?} at {res:?}");
            }
        }
    }
    fn riddled(res: Res, band: f64) -> (Store, Field) {
        let mut s = Store::new(Shape::new(res, [32, 32], 16, 16, None), 1.0);
        let c = [16.0, 16.0, 12.0];
        crate::nest::open(&mut s, [2.0, 2.0, 2.0], [30.0, 30.0, 16.0], |p| (0..3).map(|k| (p[k] - c[k]).powi(2)).sum::<f64>() < 9.0 || (p[0] - 16.0).abs() < 0.8 && (p[2] - 8.0).abs() < 0.8);
        for k in 0..60 { if let Ok(p) = s.plan_drop(fine([10.0 + (k % 7) as f64, 16.0, 20.0]), k, |_| true) { s.carry_out(&p); } }
        let f = Field::new(&s, band, 2);
        (s, f)
    }
    /// Gate 1.3b's other half: patched after every edit, or worked out afresh at the end, on
    /// demand or all at once, on one thread or three, it is the same field.
    #[test]
    fn patching_changes_nothing() {
        for (res, band) in [(Res::Mm1, 1.2), (Res::Half, 1.2), (Res::Quarter, 1.2), (Res::Quarter, 2.4)] {
            let (mut s, mut f) = riddled(res, band);
            let mut w = Work::default();
            let mut some = Field::on_demand(&s, band);
            some.ensure(&s, [16.0, 16.0, 14.0], 5.0, &mut w);
            for k in 0..400u64 {
                let r = |j: u64, a: f64, b: f64| a + (b - a) * (spread(j, k) >> 11) as f64 / (1u64 << 53) as f64;
                let p = fine([r(1, 10.0, 22.0), r(2, 10.0, 22.0), r(3, 6.0, 18.0)]);
                let plan = match k % 3 { 0 => s.plan_dig(p, k), 1 => s.plan_drop(p, k, |_| true), _ => s.plan_fill(p, p, k, |_| true) };
                let Ok(plan) = plan else { continue };
                let done = s.carry_out(&plan);
                f.update(&s, &done.flips, &mut w);
                some.update(&s, &done.flips, &mut w);
            }
            let fresh = Field::new(&s, band, 3);
            assert_eq!(f.stored(), fresh.stored());
            let g = s.brick_grid();
            let mut known = 0;
            for z in 0..g[2] { for y in 0..g[1] { for x in 0..g[0] {
                let b = [x, y, z];
                let get = |f: &Field| match f.dir.brick(b) { PLAIN => Some(f.plain_brick(b)), UNKNOWN => None, e => Some(f.bricks[e]) };
                assert!(get(&f) == get(&fresh), "{b:?} at {res:?}");
                if let Some(v) = get(&some) { known += 1; assert!(Some(v) == get(&fresh), "{b:?} on demand at {res:?}"); }
            }}}
            assert!(known > 0 && known < g[0] * g[1] * g[2]);
        }
    }
    #[test]
    fn four_at_once_are_the_same_four() {
        let (_, f) = riddled(Res::Quarter, 1.2);
        for k in 0..20_000u64 {
            let p = [0, 1, 2, 3].map(|l| [0, 1, 2].map(|j| (spread(l * 3 + j, k) % 40_000) as f32 / 1000.0 - 4.0));
            let (d, g) = f.at4(p4(p));
            for l in 0..4 {
                let (e, h) = f.at(p[l]);
                assert_eq!((d.get()[l].to_bits(), lane(g, l).map(f32::to_bits)), (e.to_bits(), h.map(f32::to_bits)), "{:?}", p[l]);
            }
        }
    }
}
