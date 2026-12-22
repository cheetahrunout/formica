//! What one ant does in a tick, twice: the study's ant (docs/VOXEL-ENGINE-STUDY.md 2.3,
//! 13 geometry samples) and the ant of spec 16 as decided on 2026-12-22 (three beads,
//! head, gaster and antennae each reached by walking along the surface).
use crate::contact::*;
use crate::field::*;
use crate::lanes::*;
use crate::nest::*;
use crate::real::*;

/// Parts that can be left out, to see what each costs.
pub const ANTENNAE: u8 = 1;
pub const CONTACT: u8 = 2;
pub const MARKS: u8 = 4;
pub const ALL: u8 = 7;

/// How a step of at most 0.5 mm along the surface finds its way.
pub const CHEAP: u8 = 0; //     one sample: distance and slope there, one correction
pub const FOOT: u8 = 1; //      the distance there, the slope over a 0.3 mm footprint (5 samples), one correction
pub const PROTOTYPE: u8 = 2; // as in the review's `pose.rs`: footprint slope, up to 4 corrections

/// How the walks of one ant are made.
pub const AS_TESTED: u8 = 0; // every step as the prototype's
pub const PLAIN: u8 = 1; //     her own step by footprint; head, gaster and antennae cheap; one after another
pub const LANES: u8 = 2; //     the same, four walks at a time

const BODY_R: f64 = 0.47;
const ARM: f64 = 1.53;
const HALF_BODY: f64 = 2.0 - BODY_R; // the capsule's straight part, each way
const CONTACT_GAP: f64 = 1.0;
const SENS_D: f64 = 4.5;
const SENS_A: f64 = 0.62;
const SPEED: f64 = 22.0;
const DT: f64 = 1.0 / 60.0;

/// Marks on surfaces: 1 mm cells in 4x4x4 bricks.
#[derive(Clone)]
pub struct Marks { top: Vec<u32>, pool: Vec<u16>, n: [usize; 3] }
impl Marks {
    fn new() -> Marks {
        let n = WORLD.map(|w| w as usize / 4);
        Marks { top: vec![NONE; n[0] * n[1] * n[2]], pool: vec![], n }
    }
    #[inline(always)] fn place<T: Real>(&self, p: V<T>) -> (usize, usize) {
        let [x, y, z] = p.map(|v| v.whole());
        ((x >> 2) + self.n[0] * ((y >> 2) + self.n[1] * (z >> 2)), (x & 3) + 4 * (y & 3) + 16 * (z & 3))
    }
    #[inline(always)] fn read<T: Real>(&self, p: V<T>) -> u16 {
        let (b, o) = self.place(p);
        match self.top.get(b) { Some(&k) if k != NONE => self.pool[k as usize * 64 + o], _ => 0 }
    }
    #[inline(always)] fn lay<T: Real>(&mut self, p: V<T>, much: u16) {
        let (b, o) = self.place(p);
        if self.top[b] == NONE {
            self.top[b] = (self.pool.len() / 64) as u32;
            self.pool.resize(self.pool.len() + 64, 0);
        }
        let v = &mut self.pool[self.top[b] as usize * 64 + o];
        *v = v.saturating_add(much);
    }
}

#[derive(Clone)]
pub struct World<T> {
    pub field: std::sync::Arc<Field>,
    pub pos: Vec<V<T>>,
    pub dir: Vec<V<T>>,
    pub id: Vec<u32>,
    rng: Vec<Rng>,
    marks: Marks,
    contact: Contact<T>,
    wide: Wide,
    pub samples: u64,
    pub touching: u64,
    pub blocked: u64,
    /// How often her middle ended a tick more than 0.1 mm off standing height.
    pub off: u64,
}

impl<T: Real> World<T> {
    pub fn new(nest: &Nest, field: std::sync::Arc<Field>, ants: usize, reach: f64) -> World<T> {
        let mut g = Rng::new(77);
        let (mut pos, mut dir) = (vec![], vec![]);
        let shallow = (nest.chambers.len() / 10).max(1).max(nest.chambers.len().min(10));
        while pos.len() < ants {
            // 60% in the ten shallowest chambers, 40% anywhere, as the study has it.
            let p = if pos.len() * 10 < ants * 6 {
                let (c, s) = nest.chambers[(g.u() * shallow as f64) as usize];
                add(c, [g.r(-0.5, 0.5) * s[1], g.r(-0.5, 0.5) * s[1], 0.0])
            } else {
                nest.points[(g.u() * nest.points.len() as f64) as usize]
            };
            if field.sample(p, 1.0 / field.res).0 > 0.3 {
                pos.push(p.map(T::of));
                dir.push(unit([g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-0.3, 0.3)]).map(T::of));
            }
        }
        World { field, pos, dir, id: (0..ants as u32).collect(), rng: (0..ants as u64).map(|i| Rng::new(i + 1000)).collect(),
                marks: Marks::new(), contact: Contact::new(ants, reach), wide: Wide::new(ants, reach), samples: 0, touching: 0, blocked: 0, off: 0 }
    }
    /// Puts ants that stand near each other near each other in memory. Ids stay.
    pub fn pack(&mut self) {
        let key = |p: V<T>| {
            let c = p.map(|x| x.whole() as u64 >> 3);
            (0..7).fold(0u64, |k, b| k | (c[0] >> b & 1) << (3 * b) | (c[1] >> b & 1) << (3 * b + 1) | (c[2] >> b & 1) << (3 * b + 2))
        };
        let mut order: Vec<usize> = (0..self.pos.len()).collect();
        order.sort_by_key(|&i| (key(self.pos[i]), self.id[i]));
        self.pos = order.iter().map(|&i| self.pos[i]).collect();
        self.dir = order.iter().map(|&i| self.dir[i]).collect();
        self.rng = order.iter().map(|&i| self.rng[i].clone()).collect();
        self.id = order.iter().map(|&i| self.id[i]).collect();
    }

    /// The study's ant, number for number as in the review's benchmark.
    pub fn study<const C: u8>(&mut self, parts: u8) {
        let t = T::of;
        let field = self.field.clone();
        let inv = t(1.0 / field.res);
        let height = t(0.5);
        let (cs, sn) = (t(SENS_A.cos()), t(SENS_A.sin()));
        if parts & CONTACT != 0 { self.contact.build::<C>(&self.pos, &self.dir, &self.id); }
        for i in 0..self.pos.len() {
            let p = self.pos[i];
            let (d, g) = field.sample(p, inv);
            let n0 = unit(g);
            let t1 = unit(cross(n0, self.dir[i]));
            let t2 = cross(t1, n0);
            let mut n = n0;
            for (side, much) in [(t1, 0.3), (t1, -0.3), (t2, 0.3), (t2, -0.3)] {
                n = add(n, unit(field.sample(madd(p, side, t(much)), inv).1));
            }
            let n = unit(n);
            let turn = t((self.rng[i].u() - 0.5) * 0.35);
            let mut h = unit(madd(self.dir[i], n, -dot(self.dir[i], n)));
            let side = cross(n, h);
            h = unit(madd(h, side, turn));
            let onto = |q: V<T>| { let (d, g) = field.sample(q, inv); (d, madd(q, unit(g), height - d)) };
            let (d2, q) = onto(madd(p, h, t(SPEED * DT)));
            let mut fits = true;
            for s in [1.5, -1.5] { fits &= field.sample(onto(madd(q, h, t(s))).1, inv).0 >= t(0.2); }
            if parts & ANTENNAE != 0 {
                let (mut best, mut way) = (0, t(0.0));
                for (c, s) in [(cs, -sn), (t(1.0), t(0.0)), (cs, sn)] {
                    let e = onto(madd(q, add(mul(h, c), mul(side, s)), t(SENS_D))).1;
                    let v = self.marks.read(e);
                    if v > best { best = v; way = s; }
                }
                h = unit(madd(h, side, way * t(0.02 / SENS_A.sin())));
            }
            if parts & CONTACT != 0 {
                let me = self.id[i];
                let mut n = 0;
                self.contact.around::<C>(q, |o, _, id| { let w = sub(o, q); n += (id != me && dot(w, w) < t(16.0)) as u64; });
                self.touching += n;
            }
            if fits && d > t(0.0) && d2 > t(-0.5) {
                self.pos[i] = q;
                self.dir[i] = h;
            } else {
                self.blocked += 1;
                let r = &mut self.rng[i];
                self.dir[i] = unit([r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0)].map(t));
                if d <= t(0.05) { self.pos[i] = madd(p, n0, t(0.3)); }
            }
            if parts & MARKS != 0 { self.marks.lay(self.pos[i], 30); }
        }
        self.samples += self.pos.len() as u64 * (10 + 3 * (parts & ANTENNAE != 0) as u64);
    }

    fn heading_noise(&mut self, i: usize) -> f64 {
        // Four uniform numbers added make a good enough normal one here.
        let r = &mut self.rng[i];
        (r.u() + r.u() + r.u() + r.u() - 2.0) * 3f64.sqrt() * 0.34 * DT.sqrt()
    }
    /// The steepest of the three marks decides which way she turns.
    #[inline(always)]
    fn way(&self, left: V<T>, ahead: V<T>, right: V<T>) -> f64 {
        let (mut best, mut way) = (0, 0.0);
        for (e, sign) in [(left, -1.0), (ahead, 0.0), (right, 1.0)] {
            let m = self.marks.read(e);
            if m > best { best = m; way = sign * 3.4 * DT; }
        }
        way
    }

    /// Spec 16, steps 3 to 7, 13, 15, 16 and 17, one walk after another.
    pub fn spec<const HOW: u8>(&mut self, parts: u8) {
        let t = T::of;
        let field = self.field.clone();
        let mut w = Walker { field: &field, inv: t(1.0 / field.res), samples: 0 };
        let need = t(need(field.res));
        let (cs, sn) = (t(SENS_A.cos()), t(SENS_A.sin()));
        if parts & CONTACT != 0 { self.contact.build::<RUNS>(&self.pos, &self.dir, &self.id); }
        for i in 0..self.pos.len() {
            let (p, old) = (self.pos[i], self.dir[i]);
            let up = w.foot(p).1;
            let a = turned(unit(madd(old, up, -dot(old, up))), up, t(self.heading_noise(i)));
            let step = t(SPEED * DT);
            let (mut q, mut b, mut v) = if HOW == AS_TESTED { w.walk::<PROTOTYPE>(p, a, up, step, 1) } else { w.walk::<FOOT>(p, a, up, step, 1) };
            let mut body = w.body::<HOW>(q, b, v);
            if w.depth(q) < need || body.2 < need || body.3 < need {
                self.blocked += 1;
                let angle = std::f64::consts::PI * (0.5 + self.rng[i].u());
                (q, b, v) = (p, add(mul(a, t(angle.cos())), mul(cross(up, a), t(angle.sin()))), up);
                body = w.body::<HOW>(q, b, v);
                if body.2 < need || body.3 < need { b = old; }
            }
            if parts & ANTENNAE != 0 {
                let side = cross(v, b);
                let mut reach = |c: T, s: T| {
                    let a = add(mul(b, c), mul(side, s));
                    if HOW == AS_TESTED { w.walk::<PROTOTYPE>(q, a, v, t(SENS_D), 9).0 } else { w.walk::<CHEAP>(q, a, v, t(SENS_D), 9).0 }
                };
                let (left, right) = (reach(cs, -sn), reach(cs, sn));
                // Straight ahead goes on from her head.
                let ahead = if HOW == AS_TESTED { reach(t(1.0), t(0.0)) } else { w.walk::<CHEAP>(body.0.0, body.0.1, body.0.2, t(SENS_D - ARM), 6).0 };
                b = turned(b, v, t(self.way(left, ahead, right)));
            }
            if parts & CONTACT != 0 {
                let (me, reach, gap) = (self.id[i], t(REACH), t(2.0 * BODY_R + CONTACT_GAP));
                let (mut ids, mut n) = ([0u32; 64], 0);
                self.contact.around::<RUNS>(q, |o, oa, id| {
                    let r = sub(o, q);
                    if dot(r, r) < reach * reach && id != me && n < 64 && pieces_apart2(q, b, o, oa, t(HALF_BODY)) < gap * gap { ids[n] = id; n += 1; }
                });
                self.touching += in_order(&mut ids[..n]);
            }
            self.pos[i] = q;
            self.dir[i] = b;
            if parts & MARKS != 0 { self.marks.lay(q, 30); }
        }
        self.samples += w.samples;
    }
    /// Share of ants whose middle bead is more than 0.1 mm off standing height.
    pub fn count_off(&mut self) {
        let inv = T::of(1.0 / self.field.res);
        self.off += self.pos.iter().filter(|p| (self.field.sample(**p, inv).0.f64() - BODY_R).abs() > 0.1).count() as u64;
    }
}

const REACH: f64 = 2.0 * HALF_BODY + 2.0 * BODY_R + CONTACT_GAP;
fn need(res: f64) -> f64 { BODY_R - if res < 0.3 { 0.10 } else if res < 0.6 { 0.15 } else { 0.25 } }
/// Contacts are used in the order of their ids, so that memory order never shows.
#[inline(always)] fn in_order(ids: &mut [u32]) -> u64 {
    ids.sort_unstable();
    std::hint::black_box(ids.first());
    ids.len() as u64
}

impl World<f32> {
    /// The rule of `spec::<PLAIN>`, bit for bit, with her head, gaster and antennae walked
    /// side by side: no walk waits for another. If the step turns out blocked, the antennae
    /// are walked again from where she stayed.
    pub fn lanes(&mut self, parts: u8) {
        let field = self.field.clone();
        let mut w = Walker { field: &field, inv: (1.0 / field.res) as f32, samples: 0 };
        let need = need(field.res) as f32;
        if parts & CONTACT != 0 { self.wide.build(&self.pos, &self.dir, &self.id); }
        for i in 0..self.pos.len() {
            let (p, old) = (self.pos[i], self.dir[i]);
            let up = w.foot4(p).1;
            let a = turned(unit(madd(old, up, -dot(old, up))), up, self.heading_noise(i) as f32);
            let (mut q, mut b, mut v) = w.step4(p, a, up, (SPEED * DT) as f32);
            let (mut ends, room) = w.ends4(q, b, v, parts & ANTENNAE != 0);
            if !(w.depth(q) >= need && room >= need) {
                self.blocked += 1;
                let angle = std::f64::consts::PI * (0.5 + self.rng[i].u());
                (q, b, v) = (p, add(mul(a, angle.cos() as f32), mul(cross(up, a), angle.sin() as f32)), up);
                let room;
                (ends, room) = w.ends4(q, b, v, parts & ANTENNAE != 0);
                if room < need {
                    // Only the straight one is hers still; the other two follow her heading.
                    b = old;
                    if parts & ANTENNAE != 0 { let ahead = ends[1]; ends = w.ends4(q, b, v, true).0; ends[1] = ahead; }
                }
            }
            if parts & ANTENNAE != 0 { b = turned(b, v, self.way(ends[0], ends[1], ends[2]) as f32); }
            if parts & CONTACT != 0 {
                let (me, gap) = (self.id[i], (2.0 * BODY_R + CONTACT_GAP) as f32);
                let (mut ids, mut n) = ([0u32; 64], 0);
                self.wide.around(q, REACH as f32, |o, oa, id| {
                    if id != me && n < 64 && pieces_apart2(q, b, o, oa, HALF_BODY as f32) < gap * gap { ids[n] = id; n += 1; }
                });
                self.touching += in_order(&mut ids[..n]);
            }
            self.pos[i] = q;
            self.dir[i] = b;
            if parts & MARKS != 0 { self.marks.lay(q, 30); }
        }
        self.samples += w.samples;
    }
}

/// `a` turned by a small angle about the unit vector `up` it is square to.
#[inline(always)]
fn turned<T: Real>(a: V<T>, up: V<T>, x: T) -> V<T> { unit(madd(a, cross(up, a), x)) }
/// The heading `a` carried from where up is `up` to where it is `n`, by the rotation that
/// takes the one to the other.
#[inline(always)]
fn carried<T: Real>(a: V<T>, up: V<T>, n: V<T>) -> V<T> {
    let one = T::of(1.0) + dot(up, n);
    let a = madd(a, add(up, n), -dot(a, n) / if one < T::of(1e-3) { T::of(1e-3) } else { one });
    unit(madd(a, n, -dot(a, n)))
}
/// Where a walk ended: the place, her heading there and her up.
type At<T> = (V<T>, V<T>, V<T>);

pub struct Walker<'a, T> { pub field: &'a Field, pub inv: T, pub samples: u64 }
impl<T: Real> Walker<'_, T> {
    #[inline(always)] fn at(&mut self, p: V<T>) -> (T, V<T>) { self.samples += 1; self.field.sample(p, self.inv) }
    #[inline(always)] fn depth(&mut self, p: V<T>) -> T { self.at(p).0 }
    /// Two directions square to `n`, for the four outer points of a footprint.
    #[inline(always)] fn across(n: V<T>) -> (V<T>, V<T>) {
        let (o, z) = (T::of(1.0), T::of(0.0));
        let flat = n[0] < T::of(0.8) && -n[0] < T::of(0.8);
        let t1 = unit(cross(n, if flat { [o, z, z] } else { [z, o, z] }));
        (t1, cross(n, t1))
    }
    /// Distance, and the slope averaged over 0.3 mm each way: her up.
    #[inline(always)] fn foot(&mut self, p: V<T>) -> (T, V<T>) {
        let (d, g) = self.at(p);
        let n = unit(g);
        let (t1, t2) = Self::across(n);
        let mut o = [n; 4];
        for (k, (side, much)) in [(t1, 0.3), (t1, -0.3), (t2, 0.3), (t2, -0.3)].into_iter().enumerate() { o[k] = unit(self.at(madd(p, side, T::of(much))).1); }
        (d, unit(add(n, add(add(o[0], o[1]), add(o[2], o[3])))))
    }
    /// One step: ahead, back to standing height, heading carried on. A correction that
    /// would undo half the step or more leaves out its part along her heading.
    #[inline(always)] fn step<const W: u8>(&mut self, p: V<T>, a: V<T>, up: V<T>, step: T) -> At<T> {
        let (high, lim) = (T::of(BODY_R), T::of(0.3));
        let clamp = |x: T| if lim < x { lim } else if x < -lim { -lim } else { x };
        let on = madd(p, a, step);
        if W == PROTOTYPE {
            let stand = |w: &mut Self, mut p: V<T>, whole: bool| {
                let mut d = w.depth(p);
                for _ in 0..4 {
                    if (high - d).f64().abs() < 0.01 { break; }
                    let n = w.foot(p).1;
                    let u = if whole { n } else { madd(n, a, -dot(n, a)) };
                    for k in [1.0, 0.5, 0.25] {
                        let q = madd(p, u, T::of(k) * clamp(high - d));
                        let e = w.depth(q);
                        if (high - e).f64().abs() < (high - d).f64().abs() - 1e-6 { p = q; d = e; break; }
                    }
                }
                p
            };
            let mut q = stand(self, on, true);
            let gone = sub(q, p);
            if dot(gone, gone) < step * step * T::of(0.25) { q = stand(self, on, false); }
            let n = self.foot(q).1;
            return (q, carried(a, up, n), n);
        }
        let (d, n) = if W == FOOT { self.foot(on) } else { let (d, g) = self.at(on); (d, unit(g)) };
        let go = clamp(high - d);
        let mut q = madd(on, n, go);
        let gone = sub(q, p);
        if dot(gone, gone) < step * step * T::of(0.25) { q = madd(on, madd(n, a, -dot(n, a)), go); }
        (q, carried(a, up, n), n)
    }
    #[inline(always)] fn walk<const W: u8>(&mut self, p: V<T>, a: V<T>, up: V<T>, dist: T, steps: usize) -> At<T> {
        let step = dist / T::from_whole(steps);
        let mut x = (p, a, up);
        for _ in 0..steps { x = self.step::<W>(x.0, x.1, x.2, step); }
        x
    }
    /// Her head and her gaster, and the room each has.
    #[inline(always)] fn body<const HOW: u8>(&mut self, p: V<T>, a: V<T>, up: V<T>) -> (At<T>, At<T>, T, T) {
        let mut go = |a: V<T>| if HOW == AS_TESTED { self.walk::<PROTOTYPE>(p, a, up, T::of(ARM), 4) } else { self.walk::<CHEAP>(p, a, up, T::of(ARM), 4) };
        let (head, gaster) = (go(a), go(a.map(|x| -x)));
        let (h, g) = (self.depth(head.0), self.depth(gaster.0));
        (head, gaster, h, g)
    }
}

impl Walker<'_, f32> {
    #[inline(always)] fn at4(&mut self, p: V4) -> (F4, V4) { self.samples += 4; self.field.sample4(p, F4::all(self.inv)) }
    #[inline(always)] fn foot4(&mut self, p: V<f32>) -> (f32, V<f32>) {
        let (d, g) = self.at(p);
        let n = unit(g);
        let (t1, t2) = Self::across(n);
        let o = unit4(self.at4(v4([madd(p, t1, 0.3), madd(p, t1, -0.3), madd(p, t2, 0.3), madd(p, t2, -0.3)])).1);
        let sum = o.map(|x| { let x = x.get(); (x[0] + x[1]) + (x[2] + x[3]) });
        (d, unit(add(n, sum)))
    }
    #[inline(always)] fn step4(&mut self, p: V<f32>, a: V<f32>, up: V<f32>, step: f32) -> At<f32> {
        let on = madd(p, a, step);
        let (d, n) = self.foot4(on);
        let go = (BODY_R as f32 - d).clamp(-0.3, 0.3);
        let mut q = madd(on, n, go);
        let gone = sub(q, p);
        if dot(gone, gone) < step * step * 0.25 { q = madd(on, madd(n, a, -dot(n, a)), go); }
        (q, carried(a, up, n), n)
    }
    /// Four cheap steps side by side.
    #[inline(always)] fn steps4(&mut self, (p, a, up): (V4, V4, V4), step: F4) -> (V4, V4, V4) {
        let (zero, one, lim) = (F4::all(0.0), F4::all(1.0), F4::all(0.3));
        let on = madd4(p, a, step);
        let (d, g) = self.at4(on);
        let n = unit4(g);
        let go = F4::all(BODY_R as f32) - d;
        let low = zero - lim;
        let go = lim.less(go).pick(lim, go.less(low).pick(low, go));
        let q = madd4(on, n, go);
        let gone = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
        let undone = dot4(gone, gone).less(step * step * F4::all(0.25));
        let q = if undone.bits() == 0 { q } else {
            let r = madd4(on, madd4(n, a, zero - dot4(n, a)), go);
            [0, 1, 2].map(|k| undone.pick(r[k], q[k]))
        };
        let c = one + dot4(up, n);
        let least = F4::all(1e-3);
        let c = c.less(least).pick(least, c);
        let a = madd4(a, [up[0] + n[0], up[1] + n[1], up[2] + n[2]], (zero - dot4(a, n)) / c);
        (q, unit4(madd4(a, n, zero - dot4(a, n))), n)
    }
    /// The ends of the left, straight and right antennae, and the least room of head and gaster.
    #[inline(always)] fn ends4(&mut self, p: V<f32>, a: V<f32>, up: V<f32>, antennae: bool) -> ([V<f32>; 3], f32) {
        let (cs, sn) = (SENS_A.cos() as f32, SENS_A.sin() as f32);
        let side = cross(up, a);
        let turn = |s: f32| add(mul(a, cs), mul(side, s));
        let (arm, sens, on) = (ARM as f32 / 4.0, SENS_D as f32 / 9.0, (SENS_D - ARM) as f32 / 6.0);
        let mut x = (all4(p), v4([turn(-sn), a, turn(sn), a.map(|x| -x)]), all4(up));
        for _ in 0..4 { x = self.steps4(x, F4::of([sens, arm, sens, arm])); }
        let room = self.at4(x.0).0.get();
        let room = if room[1] < room[3] { room[1] } else { room[3] };
        if !antennae { return ([p; 3], room); }
        for _ in 0..5 { x = self.steps4(x, F4::of([sens, on, sens, 0.0])); }
        let (left, right) = (lane(x.0, 0), lane(x.0, 2));
        let ahead = self.step::<CHEAP>(lane(x.0, 1), lane(x.1, 1), lane(x.2, 1), on).0;
        ([left, ahead, right], room)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The fast loop is the plain one, bit for bit, in every place and heading.
    #[test]
    fn lanes_change_nothing() {
        let nest = Nest::new(300, 3);
        for res in [0.5, 0.25] {
            let f = std::sync::Arc::new(Field::new(&nest, res));
            let (mut a, mut b) = (World::<f32>::new(&nest, f.clone(), 300, REACH), World::<f32>::new(&nest, f, 300, REACH));
            for k in 0..400 {
                a.spec::<PLAIN>(ALL);
                b.lanes(ALL);
                if k == 200 { b.pack(); a.pack(); }
                let bits = |w: &World<f32>| w.pos.iter().chain(&w.dir).flatten().map(|x| x.to_bits()).collect::<Vec<_>>();
                assert!(bits(&a) == bits(&b), "tick {k} at {res}");
            }
            assert_eq!((a.touching, a.blocked), (b.touching, b.blocked));
            assert!(a.blocked > 0 && a.touching > 0);
        }
    }
    /// The order ants are kept in shows in nothing but speed, apart from marks laid within a tick.
    #[test]
    fn packing_changes_nothing() {
        let nest = Nest::new(300, 4);
        let f = std::sync::Arc::new(Field::new(&nest, 0.5));
        let (mut a, mut b) = (World::<f32>::new(&nest, f.clone(), 300, REACH), World::<f32>::new(&nest, f, 300, REACH));
        for k in 0..200 { a.lanes(CONTACT); if k % 7 == 0 { b.pack(); } b.lanes(CONTACT); }
        let by_id = |w: &World<f32>| { let mut v: Vec<_> = (0..300).map(|i| (w.id[i], w.pos[i].map(f32::to_bits), w.dir[i].map(f32::to_bits))).collect(); v.sort(); v };
        assert!(by_id(&a) == by_id(&b));
    }
}
