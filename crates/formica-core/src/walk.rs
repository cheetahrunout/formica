//! Standing and walking on surfaces of any slope (spec 16 steps 3 to 11 and 16).
use crate::field::{Field, Last};
use crate::lanes::*;
use crate::params::Params;
use crate::units::Res;
use crate::vec::*;

/// No step along a surface is longer: longer ones step through thin walls (step 16).
pub(crate) const STRIDE: f32 = 0.5;
/// Most that one correction may move her towards standing height.
const PULL: f32 = 0.3;
/// Half the width of the footprint her up is averaged over (step 6c).
const FOOT: f32 = 0.3;

/// A body as walking needs it. Every bead is held at standing height, which is its radius.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub r: f32,
    /// From the middle bead to the head bead and to the gaster bead, along the surface.
    pub arm: f32,
    /// The least room a bead must have (step 4).
    pub need: f32,
    /// The queen walks the careful way throughout (step 6c).
    pub careful: bool,
}
/// `CLEAR_TOL`: the error of a surface made of voxels.
pub fn clear_tol(res: Res) -> f64 { match res { Res::Quarter => 0.10, Res::Half => 0.15, Res::Mm1 => 0.25 } }
impl Body {
    fn new(r: f64, len: f64, res: Res, careful: bool) -> Body { Body { r: r as f32, arm: (len / 2.0 - r) as f32, need: (r - clear_tol(res)) as f32, careful } }
    pub fn worker(p: &Params, res: Res) -> Body { Body::new(p.body_r, p.body_len, res, false) }
    pub fn queen(p: &Params, res: Res) -> Body { Body::new(p.queen_body_r + p.queen_gaster_allow, p.queen_body_len, res, true) }
}

/// A place on a surface, a heading along it and the way up from it (unit vectors).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stand { pub at: P, pub way: P, pub up: P }
/// Her three beads, and the least room any of them has.
#[derive(Clone, Copy, Debug)]
pub struct Pose { pub middle: Stand, pub head: Stand, pub gaster: Stand, pub room: f32 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Went {
    On,
    /// She did not fit where she was going and turned on the spot.
    Turned,
    /// Nor at the heading she drew: she keeps her pose.
    Stuck,
}

/// How a step finds its way back to the surface (step 6c). The cheapest way, distance and
/// slope from one sample, is only made four at a time (`step4`).
#[derive(Clone, Copy, PartialEq)]
enum Care { Footprint, Full }

/// A heading turned about her up by an angle small enough that its tangent will do.
#[inline(always)] pub fn turned(way: P, up: P, angle: f32) -> P { unit(madd(way, cross(up, way), angle)) }
/// A heading carried from where up is `up` to where it is `n`, by the rotation that takes the
/// one to the other (step 6a).
#[inline(always)] fn carried(way: P, up: P, n: P) -> P {
    let one = 1.0 + dot(up, n);
    let a = madd(way, add(up, n), -dot(way, n) / if one < 1e-3 { 1e-3 } else { one });
    unit(madd(a, n, -dot(a, n)))
}
#[inline(always)] fn steps(dist: f32) -> usize { ((dist / STRIDE).ceil() as usize).max(1) }
#[inline(always)] fn pull(x: f32) -> f32 { if PULL < x { PULL } else if x < -PULL { -PULL } else { x } }

impl Field {
    /// Distance, and her up: the slope averaged over her footprint.
    #[inline(always)] pub fn foot(&self, p: P) -> (f32, P) {
        let mut last = Last::NONE;
        let (d, g) = self.at_from(&mut last, p);
        let n = unit(g);
        let flat = n[0] < 0.8 && -n[0] < 0.8;
        let t1 = unit(cross(n, if flat { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
        let t2 = cross(n, t1);
        let o = unit4(self.at4_from(&mut [last; 4], p4([madd(p, t1, FOOT), madd(p, t1, -FOOT), madd(p, t2, FOOT), madd(p, t2, -FOOT)])).1);
        let sum = o.map(|x| { let x = x.get(); (x[0] + x[1]) + (x[2] + x[3]) });
        (d, unit(add(n, sum)))
    }
    /// Her up as a careful walk finds it: from the distances 0.3 mm off along each axis. It gets
    /// 91% of queens up the founding shaft; the footprint's average slope 87%, and a footprint
    /// as wide as she is 50%.
    fn slope(&self, p: P) -> P {
        let off = |k: usize, x: f32| { let mut q = p; q[k] += x; q };
        let d = self.at4(p4([off(0, FOOT), off(0, -FOOT), off(1, FOOT), off(1, -FOOT)])).0.get();
        unit([d[0] - d[1], d[2] - d[3], self.at(off(2, FOOT)).0 - self.at(off(2, -FOOT)).0])
    }
    /// To standing height above the nearest surface, or as near to it as four corrections get;
    /// `but`: without moving along this direction.
    fn settle(&self, mut p: P, r: f32, but: Option<P>) -> P {
        let mut d = self.at(p).0;
        for _ in 0..4 {
            if (r - d).abs() < 0.01 { break; }
            let n = self.slope(p);
            let u = match but { Some(a) => madd(n, a, -dot(n, a)), None => n };
            for k in [1.0, 0.5, 0.25] {
                let q = madd(p, u, k * pull(r - d));
                let e = self.at(q).0;
                if (r - e).abs() < (r - d).abs() - 1e-6 { p = q; d = e; break; }
            }
        }
        p
    }
    /// Places a body of radius `r` on the surface nearest to `at`, heading as near to `way` as
    /// the surface lets her.
    pub fn stand(&self, at: P, way: P, r: f32) -> Stand {
        let at = self.settle(at, r, None);
        let up = self.slope(at);
        Stand { at, way: unit(madd(way, up, -dot(way, up))), up }
    }
    #[inline(always)] fn step(&self, s: Stand, dist: f32, r: f32, care: Care) -> Stand {
        let on = madd(s.at, s.way, dist);
        // A correction that takes back half the step or more is made again without its part
        // along her heading (step 6b).
        let undone = |q: P| { let gone = sub(q, s.at); dot(gone, gone) < dist * dist * 0.25 };
        let (at, up) = if care == Care::Full {
            let mut q = self.settle(on, r, None);
            if undone(q) { q = self.settle(on, r, Some(s.way)); }
            (q, self.slope(q))
        } else {
            let (d, n) = self.foot(on);
            let go = pull(r - d);
            let mut q = madd(on, n, go);
            if undone(q) { q = madd(on, madd(n, s.way, -dot(n, s.way)), go); }
            (q, n)
        };
        Stand { at, way: carried(s.way, s.up, up), up }
    }
    fn walk(&self, mut s: Stand, dist: f32, r: f32, care: Care) -> Stand {
        let n = steps(dist);
        for _ in 0..n { s = self.step(s, dist / n as f32, r, care); }
        s
    }
    /// The pose of a body whose middle bead stands here. If it does not fit with her head and
    /// gaster found the cheap way, they are looked for again with care.
    pub fn pose(&self, b: &Body, s: Stand) -> Pose {
        if !b.careful { let p = self.pose_with(b, s, false); if self.fits(b, &p) { return p; } }
        self.pose_with(b, s, true)
    }
    fn pose_with(&self, b: &Body, s: Stand, careful: bool) -> Pose {
        let back = Stand { way: mul(s.way, -1.0), ..s };
        let (head, gaster, h, g) = if careful {
            let (head, gaster) = (self.walk(s, b.arm, b.r, Care::Full), self.walk(back, b.arm, b.r, Care::Full));
            (head, gaster, self.at(head.at).0, self.at(gaster.at).0)
        } else {
            // Neither waits for the other, so they go side by side.
            let n = steps(b.arm);
            let mut x = Stand4::of([s, back, s, back]);
            let mut last = [Last::NONE; 4];
            for _ in 0..n { x = self.step4(&mut last, x, F4::all(b.arm / n as f32), b.r); }
            let room = self.at4_from(&mut last, x.at).0.get();
            (x.lane(0), x.lane(1), room[0], room[1])
        };
        let m = self.at(s.at).0;
        let least = |a: f32, b: f32| if a < b { a } else { b };
        Pose { middle: s, head, gaster, room: least(m, least(h, g)) }
    }
    /// Does she fit (step 4)? Her middle must also be her arm's length or more from the sides of
    /// the world (spec 01 step 15). So no side ever stops her from turning. (Tried first: every
    /// bead inside. Ants who came to walk along a side could not turn away from it, and after an
    /// hour a third of all who walked stood blocked there.)
    #[inline(always)] pub fn fits(&self, b: &Body, p: &Pose) -> bool {
        let size = |k: usize| self.shape.n[k] as f32 * self.shape.res.mm() as f32;
        p.room >= b.need && (0..2).all(|k| p.middle.at[k] >= b.arm && p.middle.at[k] <= size(k) - b.arm)
    }

    /// One tick of walking (steps 6 and 7): `dist` mm along `way`, turned first by `turn`. If
    /// she does not fit there she turns on the spot by the angle `draw` gives.
    pub fn advance(&self, b: &Body, pose: &Pose, turn: f32, dist: f32, draw: impl FnOnce() -> f32) -> (Pose, Went) {
        let was = pose.middle;
        let up = if b.careful { self.slope(was.at) } else { self.foot(was.at).1 };
        let s = Stand { at: was.at, way: turned(unit(madd(was.way, up, -dot(was.way, up))), up, turn), up };
        // Blocked is only what is blocked to a careful walk as well: the cheap one errs in tight
        // places, where 34% of ants did not get through 1.2 mm.
        for care in [Care::Footprint, Care::Full] {
            if b.careful && care == Care::Footprint { continue; }
            let there = self.pose(b, self.walk(s, dist, b.r, care));
            if self.fits(b, &there) { return (there, Went::On); }
        }
        let angle = draw();
        let way = add(mul(s.way, libm::cosf(angle)), mul(cross(up, s.way), libm::sinf(angle)));
        let here = self.pose(b, Stand { way, ..s });
        if self.fits(b, &here) { return (here, Went::Turned); }
        // The very pose she had: worked out again it can come out otherwise, and not fit, if
        // the ground has changed.
        (*pose, Went::Stuck)
    }

    /// She stands in the air: the ground she stood on is gone (step 8), farther away than one
    /// step along a surface would take her back to.
    #[inline] pub fn is_adrift(&self, b: &Body, at: P) -> bool { self.at(at).0 > b.r + STRIDE }
    /// Straight down to the first surface, with her heading as it was. The soil under the
    /// world ends every fall.
    pub fn fall(&self, b: &Body, mut s: Stand) -> Stand {
        // No step is longer than the room there is, so she passes nothing.
        loop {
            let room = self.at(s.at).0 - b.r;
            if room < 0.05 || s.at[2] < 0.0 { return self.stand(s.at, s.way, b.r); }
            s.at[2] -= if room < STRIDE { room } else { STRIDE };
        }
    }

    /// Where her antennae read (step 16): left, straight ahead and right. The straight one goes
    /// on from her head.
    pub fn antennae(&self, b: &Body, p: &Pose, reach: f32, spread: f32) -> [Stand; 3] {
        let s = p.middle;
        let (cs, sn) = (libm::cosf(spread), libm::sinf(spread));
        let side = cross(s.up, s.way);
        let way = |sn: f32| add(mul(s.way, cs), mul(side, sn));
        if b.careful {
            let go = |s: Stand, dist: f32| self.walk(s, dist, b.r, Care::Full);
            return [go(Stand { way: way(sn), ..s }, reach), go(p.head, reach - b.arm), go(Stand { way: way(-sn), ..s }, reach)];
        }
        let (n, m) = (steps(reach), steps(reach - b.arm));
        let (far, on) = (reach / n as f32, (reach - b.arm) / m as f32);
        let mut x = Stand4::of([Stand { way: way(sn), ..s }, p.head, Stand { way: way(-sn), ..s }, s]);
        let (mut ahead, mut last) = (p.head, [Last::NONE; 4]);
        for k in 0..n {
            x = self.step4(&mut last, x, F4::of([far, on, far, 0.0]), b.r);
            if k + 1 == m { ahead = x.lane(1); }
        }
        [x.lane(0), ahead, x.lane(2)]
    }

    /// Four cheap steps side by side, with one sample for each. No lane knows of the others.
    #[inline(always)] fn step4(&self, last: &mut [Last; 4], s: Stand4, dist: F4, r: f32) -> Stand4 {
        let (zero, one, lim) = (F4::all(0.0), F4::all(1.0), F4::all(PULL));
        let on = madd4(s.at, s.way, dist);
        let (d, g) = self.at4_from(last, on);
        let n = unit4(g);
        let go = F4::all(r) - d;
        let low = F4::all(-PULL);
        let go = lim.less(go).pick(lim, go.less(low).pick(low, go));
        let q = madd4(on, n, go);
        let gone = [q[0] - s.at[0], q[1] - s.at[1], q[2] - s.at[2]];
        let undone = dot4(gone, gone).less(dist * dist * F4::all(0.25));
        let at = if undone.bits() == 0 { q } else {
            let r = madd4(on, madd4(n, s.way, zero - dot4(n, s.way)), go);
            [0, 1, 2].map(|k| undone.pick(r[k], q[k]))
        };
        let c = one + dot4(s.up, n);
        let least = F4::all(1e-3);
        let c = c.less(least).pick(least, c);
        let a = madd4(s.way, [s.up[0] + n[0], s.up[1] + n[1], s.up[2] + n[2]], (zero - dot4(s.way, n)) / c);
        Stand4 { at, way: unit4(madd4(a, n, zero - dot4(a, n))), up: n }
    }
}
#[derive(Clone, Copy)]
struct Stand4 { at: P4, way: P4, up: P4 }
impl Stand4 {
    #[inline(always)] fn of(s: [Stand; 4]) -> Stand4 { Stand4 { at: p4(s.map(|s| s.at)), way: p4(s.map(|s| s.way)), up: p4(s.map(|s| s.up)) } }
    #[inline(always)] fn lane(&self, l: usize) -> Stand { Stand { at: lane(self.at, l), way: lane(self.way, l), up: lane(self.up, l) } }
}

/// Share of her speed on open ground, by the way up from it (step 11): 1 as far as
/// `SLOPE_SLOW_ANGLE`, then in a straight line down to `SLOPE_SLOW_K` at 60 degrees.
pub fn slope_factor(up: P, p: &Params) -> f32 {
    let from = p.slope_slow_angle;
    // Most ground is flat enough to need no angle.
    if up[2] as f64 >= libm::cos(from.to_radians()) { return 1.0; }
    let tilt = libm::acos((up[2] as f64).clamp(-1.0, 1.0)).to_degrees();
    (1.0 - (1.0 - p.slope_slow_k) * ((tilt - from) / (60.0 - from)).min(1.0)) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{nest, store::*};
    use crate::units::*;

    /// The soil is taken away under an ant on the edge of a hole: she lands on its floor.
    #[test]
    fn she_falls_when_the_ground_goes() {
        for res in Res::ALL {
            let p = Params::default();
            let mut s = Store::new(Shape::new(res, [32, 32], 24, 16, None), 1.0);
            let mut f = Field::new(&s, 1.2, 1);
            let b = Body::worker(&p, res);
            let was = f.stand([16.1, 16.2, 24.5], [1.0, 0.0, 0.0], b.r);
            assert!(!f.is_adrift(&b, was.at) && (was.at[2] - 24.47).abs() < 0.05);
            nest::open(&mut s, [10.0, 10.0, 14.0], [22.0, 22.0, 24.0], |p| p[0] > 10.0 && p[0] < 22.0 && p[1] > 10.0 && p[1] < 22.0 && p[2] > 14.0);
            f = Field::new(&s, 1.2, 1);
            assert!(f.is_adrift(&b, was.at));
            let now = f.fall(&b, was);
            assert!((now.at[2] - 14.47).abs() < 0.06 && now.at[0] == was.at[0] && now.up[2] > 0.99, "{now:?}");
            assert!(f.fits(&b, &f.pose(&b, now)));
        }
    }
    #[test]
    fn slopes_slow_her_as_the_spec_says() {
        let p = Params::default();
        let at = |tilt: f64| slope_factor([tilt.to_radians().sin() as f32, 0.0, tilt.to_radians().cos() as f32], &p);
        for (tilt, want) in [(0.0, 1.0), (34.9, 1.0), (47.5, 0.665), (60.0, 0.33), (90.0, 0.33), (180.0, 0.33)] { assert!((at(tilt) - want).abs() < 1e-4, "{tilt}: {}", at(tilt)); }
    }
}
