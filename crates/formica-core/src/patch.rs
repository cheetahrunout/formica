//! The open space around an ant that is joined to where she is without leaving a ball about
//! her (spec 16 steps 18 and 21). What lies behind a wall is not part of it, however near.
//! Worked out a row of voxels at a time, and only when a rule asks.
use crate::field::Field;
use crate::store::Vox;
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
            let at = |y, z| patch.rows[patch.index(y, z)];
            let r = at(y, z);
            let beside = r.inside | r.inside << 1 | r.inside >> 1 | at(y - 1, z).inside | at(y + 1, z).inside | at(y, z - 1).inside | at(y, z + 1).inside;
            let mut b = (r.inside | beside & !r.open) & r.ball;
            while b != 0 {
                let c = [b.trailing_zeros() as i32, y, z];
                b &= b - 1;
                let d = self.value(add_vox(patch.lo, c)).abs();
                if d < patch.mm && ahead(patch.middle(c)) { area += (patch.mm - d) * patch.mm; }
            }
        }}
        n as f32 / area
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
