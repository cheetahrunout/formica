//! The open space around an ant that is joined to where she is without leaving a ball about
//! her (spec 16 steps 18 and 21). What lies behind a wall is not part of it, however near.
//! Worked out a row of voxels at a time, and only when a rule asks.
use crate::field::Field;
use crate::store::{Material::Spoil, Store, Vox};
use crate::units::PELLET;
use crate::vec::*;
use crate::walk::*;

/// Voxels along x at one y and z of the box around her.
#[derive(Clone, Copy, Default)]
struct Row {
    known: bool,
    /// Those with room enough, and those within the ball.
    open: u64,
    ball: u64,
    /// Reached within the ball, and reached just outside it.
    inside: u64,
    edge: u64,
    /// Reached, and not gone on from yet.
    new: u64,
}
struct Patch<'a> {
    f: &'a Field,
    at: P,
    reach: f32,
    least: i8,
    mm: f32,
    /// The first voxel of the box, and how many along each side.
    lo: Vox,
    side: i32,
    rows: Vec<Row>,
}

/// The voxels of a row whose middle is within `reach` of `at`, by their place from `lo` on.
fn ball_row(at: P, reach: f32, lo: Vox, mm: f32, y: i32, z: i32) -> u64 {
    let d = |k: usize, i: i32| ((lo[k] + i) as f32 + 0.5) * mm - at[k];
    let left = reach * reach - d(1, y) * d(1, y) - d(2, z) * d(2, z);
    if left < 0.0 { return 0; }
    let (x, w) = (at[0] / mm - 0.5 - lo[0] as f32, left.sqrt() / mm);
    let (from, to) = (((x - w).ceil() as i32).max(0), ((x + w).floor() as i32).min(63));
    if from > to { 0 } else { (!0u64 >> (63 - (to - from))) << from }
}
/// Every bit of `within` that joins one of `s` along the row.
fn along(mut s: u64, within: u64) -> u64 {
    s &= within;
    let (mut left, mut right) = (within, within);
    let (mut l, mut r) = (s, s);
    for k in [1, 2, 4, 8, 16, 32] {
        l |= left & l << k;
        left &= left << k;
        r |= right & r >> k;
        right &= right >> k;
    }
    l | r
}

impl<'a> Patch<'a> {
    /// Goes wherever there is `room` mm to the nearest surface.
    fn new(f: &'a Field, at: P, reach: f32, room: f32) -> Patch<'a> {
        let mm = f.shape.res.mm() as f32;
        // One more for the edge, and one because she is not in the middle of her voxel.
        let n = (reach / mm).ceil() as i32 + 2;
        let side = 2 * n + 1;
        assert!(side <= 64, "{reach} mm is too far");
        let mut p = Patch { f, at, reach, least: f.at_least(room), mm, lo: at.map(|x| (x / mm).floor() as i32 - n), side, rows: vec![Row::default(); (side * side) as usize] };
        // Of the voxels around her, the nearest with room.
        let mut around: Vec<Vox> = (0..27).map(|k| [n + k % 3 - 1, n + k / 3 % 3 - 1, n + k / 9 - 1]).collect();
        around.sort_by(|a, b| p.far(*a).total_cmp(&p.far(*b)));
        let mut todo = vec![];
        if let Some(c) = around.into_iter().find(|c| p.row(c[1], c[2]).open >> c[0] & 1 != 0) { let i = p.index(c[1], c[2]); p.rows[i].new = 1 << c[0]; todo.push([c[1], c[2]]); }
        while let Some([y, z]) = todo.pop() {
            let r = p.row(y, z);
            let got = along(std::mem::take(&mut r.new), r.open & r.ball) & !r.inside;
            r.inside |= got;
            r.edge |= (got << 1 | got >> 1) & r.open & !r.ball;
            if got == 0 { continue; }
            for [y, z] in [[y - 1, z], [y + 1, z], [y, z - 1], [y, z + 1]] {
                let r = p.row(y, z);
                r.edge |= got & r.open & !r.ball;
                let more = got & r.open & r.ball & !r.inside & !r.new;
                if more != 0 { if r.new == 0 { todo.push([y, z]); } r.new |= more; }
            }
        }
        p
    }
    fn index(&self, y: i32, z: i32) -> usize { (z * self.side + y) as usize }
    fn row(&mut self, y: i32, z: i32) -> &mut Row {
        let i = self.index(y, z);
        if !self.rows[i].known {
            let open = self.f.row(self.lo, y, z, self.side, self.least);
            let ball = ball_row(self.at, self.reach, self.lo, self.mm, y, z);
            self.rows[i] = Row { known: true, open, ball, ..Row::default() };
        }
        &mut self.rows[i]
    }
    /// Those that share a face with a reached one in the same place of a row, or are one.
    fn beside(&self, y: i32, z: i32) -> u64 {
        let at = |y, z| self.rows[self.index(y, z)].inside;
        let r = at(y, z);
        r | r << 1 | r >> 1 | at(y - 1, z) | at(y + 1, z) | at(y, z - 1) | at(y, z + 1)
    }
    fn middle(&self, c: Vox) -> P { [0, 1, 2].map(|k| ((self.lo[k] + c[k]) as f32 + 0.5) * self.mm) }
    fn far(&self, c: Vox) -> f32 { let d = sub(self.middle(c), self.at); dot(d, d) }
    fn holds(&self, at: P) -> bool {
        let c = [0, 1, 2].map(|k| (at[k] / self.mm).floor() as i32 - self.lo[k]);
        c.iter().all(|x| (0..self.side).contains(x)) && self.rows[self.index(c[1], c[2])].inside >> c[0] & 1 != 0
    }
    /// The mean of some of its voxels, chosen a row at a time.
    fn mean(&self, bits: impl Fn(i32, i32, &Row) -> u64) -> Option<P> {
        let (mut sum, mut n) = ([0i64; 3], 0);
        for z in 0..self.side { for y in 0..self.side {
            let mut b = bits(y, z, &self.rows[self.index(y, z)]);
            let k = b.count_ones() as i64;
            (sum[1], sum[2], n) = (sum[1] + y as i64 * k, sum[2] + z as i64 * k, n + k);
            while b != 0 { sum[0] += b.trailing_zeros() as i64; b &= b - 1; }
        }}
        (n > 0).then(|| [0, 1, 2].map(|k| ((self.lo[k] as f64 + sum[k] as f64 / n as f64 + 0.5) * self.mm as f64) as f32))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rise { Up, Level, Down }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Passage {
    /// The angle about her up from the first one, from 0 to a full turn.
    pub turn: f32,
    /// Which way it goes against gravity where it leaves the patch.
    pub rise: Rise,
}

impl Field {
    /// Of these places, how many are in front of a bead in the space open to it, for each mm2
    /// of surface there.
    pub fn crowd_ahead(&self, s: &Stand, reach: f32, others: &[P]) -> f32 {
        let ahead = |p: P| dot(sub(p, s.at), s.way) > 0.0;
        let patch = Patch::new(self, s.at, reach, 0.0);
        let n = others.iter().filter(|o| ahead(**o) && patch.holds(**o)).count();
        if n == 0 { return 0.0; }
        // Each voxel beside a surface stands for an area that falls in a straight line to nothing
        // one voxel away from it, on either side: a flat surface comes out right wherever it lies.
        let (mut area, side) = (0.0, patch.side);
        for z in 1..side - 1 { for y in 1..side - 1 {
            let r = patch.rows[patch.index(y, z)];
            let mut b = (r.inside | patch.beside(y, z) & !r.open) & r.ball;
            while b != 0 {
                let c = [b.trailing_zeros() as i32, y, z];
                b &= b - 1;
                let d = self.value(add_vox(patch.lo, c)).abs();
                if d < patch.mm && ahead(patch.middle(c)) { area += (patch.mm - d) * patch.mm; }
            }
        }}
        n as f32 / area
    }

    /// How many pellets of loose spoil are within `reach` of a place and bare to the space open
    /// to it (spec 17 step 3): as many as their bare surface has faces of `face` mm2, and as
    /// lie in crumbs, but no more than there is spoil for.
    pub fn pellets(&self, s: &Store, at: P, reach: f32, face: f32) -> f32 {
        let mm = self.shape.res.mm() as f32;
        let [lo, hi] = [-reach, reach].map(|d| at.map(|x| ((x + d) / mm).floor() as i32));
        if !s.has_spoil(lo, hi) { return 0.0; }
        let patch = Patch::new(self, at, reach, 0.0);
        let (mut area, mut crumbs) = (0.0, 0);
        for z in 1..patch.side - 1 { for y in 1..patch.side - 1 {
            let r = patch.rows[patch.index(y, z)];
            // As in `crowd_ahead`, from the solid side alone.
            let mut b = patch.beside(y, z) & !r.open;
            while b != 0 {
                let c = [b.trailing_zeros() as i32, y, z];
                b &= b - 1;
                let v = add_vox(patch.lo, c);
                let d = self.value(v).abs();
                if d >= mm || s.material(v) != Some(Spoil) { continue; }
                // Where the surface is that it stands for: towards the open voxels beside it. (The
                // field's slope is taken from one side there, and points past a lone voxel.)
                let is = |x: i32, y, z| (patch.rows[patch.index(y, z)].inside >> x & 1) as f32;
                let [x, ..] = c;
                let out = [is(x + 1, y, z) - is(x - 1, y, z), is(x, y + 1, z) - is(x, y - 1, z), is(x, y, z + 1) - is(x, y, z - 1)];
                let l = dot(out, out).sqrt();
                let p = sub(if l > 0.0 { madd(patch.middle(c), out, d / l) } else { patch.middle(c) }, at);
                if dot(p, p) <= reach * reach { area += 2.0 * (mm - d) * mm; }
            }
            // Crumbs lie on something.
            let mut b = r.inside & !patch.rows[patch.index(y, z - 1)].open;
            while b != 0 { crumbs += s.held(add_vox(patch.lo, [b.trailing_zeros() as i32, y, z])).spoil; b &= b - 1; }
        }}
        let bare = area / face + crumbs as f32 / PELLET as f32;
        if bare <= 1.0 { return bare; }
        let mut all = 0;
        for z in lo[2]..=hi[2] { for y in lo[1]..=hi[1] {
            let mut b = ball_row(at, reach, lo, mm, y - lo[1], z - lo[2]);
            while b != 0 {
                let v = [lo[0] + b.trailing_zeros() as i32, y, z];
                b &= b - 1;
                if s.is_loose(v) { all += s.held(v).spoil; }
            }
            if all as f32 >= bare * PELLET as f32 { return bare; }
        }}
        all as f32 / PELLET as f32
    }

    /// The separate pieces of open space, each wide enough for her, that cross the edge of the
    /// ball of `reach` mm about her and that she can get to without leaving it.
    pub fn passages(&self, b: &Body, s: &Stand, reach: f32, level: f64) -> Vec<Passage> {
        let mut patch = Patch::new(self, s.at, reach, b.need);
        let (up, back) = (s.up, mul(s.way, -1.0));
        let left = cross(up, back);
        let steep = libm::sin(level.to_radians()) as f32;
        let mut found: Vec<Passage> = vec![];
        for z in 0..patch.side { for y in 0..patch.side { loop {
            let i = patch.index(y, z);
            let edge = patch.rows[i].edge;
            if edge == 0 { break; }
            // One piece, joined by faces, edges or corners.
            let mut piece = vec![0u64; patch.rows.len()];
            let mut todo = vec![[y, z]];
            patch.rows[i].new = edge & edge.wrapping_neg();
            while let Some([y, z]) = todo.pop() {
                let i = patch.index(y, z);
                let got = along(std::mem::take(&mut patch.rows[i].new), patch.rows[i].edge);
                patch.rows[i].edge &= !got;
                piece[i] |= got;
                let wide = got | got << 1 | got >> 1;
                for k in 0..9 {
                    let [y, z] = [y + k % 3 - 1, z + k / 3 - 1];
                    if !(0..patch.side).contains(&y) || !(0..patch.side).contains(&z) { continue; }
                    let i = patch.index(y, z);
                    let more = wide & patch.rows[i].edge & !patch.rows[i].new;
                    if more != 0 { if patch.rows[i].new == 0 { todo.push([y, z]); } patch.rows[i].new |= more; }
                }
            }
            let out = patch.mean(|y, z, _| piece[patch.index(y, z)]).unwrap();
            // Which way it goes: from the middle of what she can reach near by.
            let near = patch.mean(|y, z, r| if r.inside == 0 { 0 } else { r.inside & ball_row(out, 2.5, patch.lo, patch.mm, y, z) });
            let way = unit(sub(out, near.unwrap_or(s.at)));
            let to = sub(out, s.at);
            let rise = if way[2] > steep { Rise::Up } else if way[2] < -steep { Rise::Down } else { Rise::Level };
            found.push(Passage { turn: libm::atan2f(dot(to, left), dot(to, back)), rise });
        }}}
        let Some(first) = found.iter().map(|p| p.turn).min_by(|a, b| a.abs().total_cmp(&b.abs())) else { return found };
        for p in &mut found { p.turn -= first; if p.turn < 0.0 { p.turn += std::f32::consts::TAU; } }
        found.sort_by(|a, b| a.turn.total_cmp(&b.turn));
        found
    }
}
fn add_vox(a: Vox, b: Vox) -> Vox { [0, 1, 2].map(|k| a[k] + b[k]) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{draw::spread, nest, params::Params, store::*, units::Res};

    /// Against a flood of single voxels.
    #[test]
    fn it_reaches_what_a_plain_flood_reaches() {
        for res in Res::ALL {
            let mut s = Store::new(Shape::new(res, [64, 64], 40, 8, None), 1.0);
            nest::founding(&mut s, &Params::default());
            // Galleries here and there, some of them only just wide enough.
            for k in 0..14u64 {
                let r = |j: u64, a: f64, b: f64| a + (b - a) * (spread(j, k) % 1000) as f64 / 1000.0;
                let (a, d, wide) = ([r(1, 24.0, 40.0), r(2, 24.0, 40.0), r(3, 10.0, 20.0)], [r(4, -1.0, 1.0), r(5, -1.0, 1.0), r(6, -1.0, 1.0)], r(7, 0.4, 1.6));
                nest::open(&mut s, a.map(|x| x - 9.0), a.map(|x| x + 9.0), |p| { let q = [0, 1, 2].map(|k| p[k] - a[k]); let t = (0..3).map(|k| q[k] * d[k]).sum::<f64>(); (0..3).map(|k| q[k] * q[k]).sum::<f64>() - t * t / (0..3).map(|k| d[k] * d[k]).sum::<f64>() < wide * wide });
            }
            let f = Field::new(&s, 1.2, 1);
            let mut reached = 0;
            for k in 0..60u64 {
                let at = [0, 1, 2].map(|j| if j < 2 { 26.0 } else { 11.0 } + (spread(j as u64 + 20, k) % 12_000) as f32 / 1000.0 + 0.00037);
                let need = [0.0, 0.32][k as usize % 2];
                if f.at(at).0 < need + 0.2 { continue; }
                let p = Patch::new(&f, at, 4.0, need);
                let first = (0..p.side).flat_map(|z| (0..p.side).flat_map(move |y| (0..p.side).map(move |x| [x, y, z]))).filter(|c| p.f.value(add_vox(p.lo, *c)) >= need.max(1e-3)).min_by(|a, b| p.far(*a).total_cmp(&p.far(*b))).unwrap();
                let far = |c: Vox| p.far(c).sqrt();
                // Some lie so near the edge that one way of rounding does not agree with another.
                if (0..p.side).any(|z| (0..p.side).any(|y| (0..p.side).any(|x| (far([x, y, z]) - 4.0).abs() < 3e-6))) { continue; }
                let (mut inside, mut edge) = (vec![first], vec![]);
                let mut k = 0;
                while k < inside.len() {
                    for d in [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]] {
                        let c = add_vox(inside[k], d);
                        if f.value(add_vox(p.lo, c)) < need.max(1e-3) { continue; }
                        let to = if far(c) <= 4.0 { &mut inside } else { &mut edge };
                        if !to.contains(&c) { to.push(c); }
                    }
                    k += 1;
                }
                let bits = |which: fn(&Row) -> u64| -> usize { p.rows.iter().map(|r| which(r).count_ones() as usize).sum() };
                assert_eq!((bits(|r| r.inside), bits(|r| r.edge)), (inside.len(), edge.len()), "{at:?} at {res:?}");
                assert!(inside.iter().all(|c| p.rows[p.index(c[1], c[2])].inside >> c[0] & 1 == 1));
                assert!(edge.iter().all(|c| p.rows[p.index(c[1], c[2])].edge >> c[0] & 1 == 1));
                reached += inside.len();
            }
            assert!(reached > 1000, "{reached}");
        }
    }
}

#[cfg(test)]
mod spoil_tests {
    use super::*;
    use crate::{draw::*, random::*, store::{Material::*, *}, units::*};

    /// By the voxels alone: the open ones joined to her head within reach, and the faces they
    /// share with spoil. Right for a level bed; on a slope it counts the steps.
    fn plain(s: &Store, head: P, reach: f64) -> f64 {
        let (mm, n) = (s.shape.res.mm(), (reach * s.shape.res.per_mm() as f64).ceil() as i32 + 1);
        let c = head.map(|x| (x as f64 / mm).floor() as i32);
        let far = |p: [f64; 3]| (0..3).map(|i| (p[i] - head[i] as f64).powi(2)).sum::<f64>().sqrt();
        let middle = |v: Vox| v.map(|x| (x as f64 + 0.5) * mm);
        let (mut found, mut i) = (vec![c], 0);
        let (mut faces, mut crumbs, mut all) = (0, 0, 0);
        while i < found.len() {
            let v = found[i];
            i += 1;
            crumbs += s.held(v).spoil;
            for d in 0..6 {
                let mut w = v;
                w[d / 2] += if d % 2 == 0 { 1 } else { -1 };
                if !s.shape.holds(w) { continue; }
                let face = [0, 1, 2].map(|k| (middle(v)[k] + middle(w)[k]) / 2.0);
                if s.is_solid(w) { faces += (s.material(w) == Some(Spoil) && far(face) <= reach) as i32; }
                else if far(middle(w)) <= reach && !found.contains(&w) { found.push(w); }
            }
        }
        for z in -n..=n { for y in -n..=n { for x in -n..=n {
            let v = [c[0] + x, c[1] + y, c[2] + z];
            if s.shape.holds(v) && far(middle(v)) <= reach && s.is_loose(v) { all += s.held(v).spoil; }
        }}}
        let pellets = |u: u32| u as f64 / PELLET as f64;
        (faces as f64 * mm * mm / face(s) as f64 + pellets(crumbs)).min(pellets(all))
    }
    /// What a pellet of it covers.
    fn face(s: &Store) -> f32 { libm::pow(PELLET as f64 / s.full(Spoil) as f64, 2.0 / 3.0) as f32 * (s.shape.res.mm() * s.shape.res.mm()) as f32 }
    const REACH: f32 = 1.47;
    /// Soil with a cavity 12 mm wide and 4 high in it; what lies below 10 mm is as `of` says.
    fn room(res: Res, bulk: f64, of: impl Fn([f64; 3]) -> Material) -> Store {
        let mut s = Store::new(Shape::new(res, [24, 24], 16, 8, None), bulk);
        let k = res.per_mm();
        crate::nest::open(&mut s, [6.0, 6.0, 6.0], [18.0, 18.0, 14.0], |q| (0..2).all(|i| q[i] > 6.0 && q[i] < 18.0) && q[2] > 6.0 && q[2] < 14.0);
        for z in 6 * k..14 * k { for y in 6 * k..18 * k { for x in 6 * k..18 * k {
            let m = of([x, y, z].map(|c| (c as f64 + 0.5) * res.mm()));
            if m != Air { s.put([x, y, z], Held::only(m, s.full(m))); }
        }}}
        s
    }
    fn count(s: &Store, at: P) -> f32 { Field::new(s, 1.2, 1).pellets(s, at, REACH, face(s)) }

    /// Spec 17 step 3: about 15 on a level bed (arithmetic: 6.1 mm2 of surface, 14.3 pellets of
    /// it in reach), at every resolution.
    #[test]
    fn on_a_bed_of_spoil_she_touches_fifteen() {
        for res in Res::ALL { for bulk in [1.0, 1.3] {
            let s = room(res, bulk, |q| if q[2] < 10.0 { Spoil } else { Air });
            let f = Field::new(&s, 1.2, 1);
            let all: Vec<f32> = (0..200).map(|k| { let r = |j| share(spread(k, j)) as f32; f.pellets(&s, [11.0 + r(0), 11.0 + r(1), 10.47], REACH, face(&s)) }).collect();
            let mean = all.iter().sum::<f32>() / 200.0;
            let (least, most) = all.iter().fold((99f32, 0f32), |a, x| (a.0.min(*x), a.1.max(*x)));
            println!("{res:?} bulk {bulk}: {mean:.1}, from {least:.1} to {most:.1}");
            // Looser spoil has bigger pellets.
            let want = 14.3 / bulk as f32;
            assert!((mean / want - 1.0).abs() < 0.12, "{res:?} {bulk}: {mean}, not {want}");
        }}
    }
    /// One pellet is one, though it has five bare faces; two are two.
    #[test]
    fn a_lone_pellet_counts_once() {
        for res in Res::ALL { for bulk in [1.0, 1.3] {
            let mut s = room(res, bulk, |q| if q[2] < 10.0 { Soil } else { Air });
            for n in 1..=2 {
                let p = s.plan_drop(fine([12.1, 12.1, 12.0]), n, |_| true).unwrap();
                s.carry_out(&p);
                let got = count(&s, [11.6, 12.1, 10.47]);
                assert!((got - n as f32).abs() < 0.02, "{res:?} {bulk}: {got} for {n}");
            }
        }}
    }
    #[test]
    fn buried_pellets_are_not_touched() {
        for res in Res::ALL {
            let mm = res.mm();
            // Under as thin a layer of soil as there can be; and beyond a wall of it.
            let under = room(res, 1.0, |q| if q[2] < 10.0 - mm { Spoil } else if q[2] < 10.0 { Soil } else { Air });
            assert_eq!(count(&under, [12.1, 12.1, 10.47]), 0.0, "{res:?}");
            let beyond = room(res, 1.0, |q| if q[2] < 10.0 || (0.0..1.0).contains(&(q[1] - 12.0)) { Soil } else if q[1] > 14.0 && q[2] < 12.0 { Spoil } else { Air });
            assert_eq!(count(&beyond, [12.1, 11.5, 10.5]), 0.0, "{res:?}");
            let same = room(res, 1.0, |q| if q[2] < 10.0 { Soil } else if q[1] > 12.0 && q[2] < 12.0 { Spoil } else { Air });
            // By arithmetic 9 of a wall that far, less what the floor hides.
            let n = count(&same, [12.1, 11.5, 10.5]);
            assert!(n > 5.0 && n < 12.0, "{res:?}: {n}");
            // In the thick of it she touches no more than what is bare.
            let deep = room(res, 1.0, |q| if q[2] < 10.0 || (q[1] - 12.0).abs() > 1.0 { Spoil } else { Air });
            let n = count(&deep, [12.1, 12.0, 10.5]);
            assert!(n > 15.0 && n < 40.0, "{res:?}: {n}");
        }
    }
    /// Wherever ants come among what they themselves have dug and dropped.
    #[test]
    fn as_many_as_the_voxels_say() {
        let one = |res: Res| {
            let mut w = small_world(res, 60, 5, 1);
            let busy = AtRandom { dig: 2.0, drop: 1.0, touch: 1.0, ..AtRandom::default() };
            let (mut n, mut mine, mut theirs, mut none) = (0, 0.0, 0.0, 0);
            w.run(3000, 1, &busy, |w| if w.tick % 150 == 0 { for a in w.ants() {
                let (x, y) = (w.field.pellets(&w.store, a.pose.head.at, REACH, face(&w.store)) as f64, plain(&w.store, a.pose.head.at, REACH as f64));
                if y == 0.0 { none += 1; assert!(x < 1.5, "{res:?}: {x} at {:?} and there is none", a.pose.head.at); continue; }
                (n, mine, theirs) = (n + 1, mine + x, theirs + y);
                // Steps count for up to 1.7 times the slope they stand for.
                assert!(x < 1.4 * y + 1.5 && x > 0.45 * y - 1.5, "{res:?}: {x} against {y} at {:?}", a.pose.head.at);
            }});
            println!("{res:?}: {n} times some, {none} none; {:.2} on average, counted plainly {:.2}", mine / n as f64, theirs / n as f64);
            assert!(n > 100 && none > 100);
            assert!((mine / theirs - 1.0).abs() < 0.2, "{res:?}");
        };
        std::thread::scope(|s| for res in Res::ALL { s.spawn(move || one(res)); });
    }
}
