//! What ants leave on surfaces (spec 04 steps 1 to 5 and 15 to 19; plan 3.4): trail, home mark
//! and their like, which are laid by walking, and the use mark, which counts who is there.
//!
//! A storage element is a cube of `FIELD_RES` that holds an open voxel sharing a face with a
//! solid one: about `FIELD_RES` squared of surface. It holds a density, in whole steps of
//! `FIELD_STEP`. No rule sees an element: marks are laid along a strip and read at a point.
use crate::dir::*;
use crate::draw::*;
use crate::edit::Flip;
use crate::field::Field;
use crate::hash::Hash;
use crate::lanes::*;
use crate::params::Params;
use crate::store::*;
use crate::vec::*;
use crate::world::TICK;

/// `FIELD_STEP`, per mm2.
pub const STEP: f64 = 1e-6;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    Trail, Home, Forager,
    /// The junction marks, one for each of `JUNCTION_KINDS`.
    Brood, Food,
    /// Ants per mm2, averaged over `USE_TAU` (spec 07 step 1).
    Use,
    /// Ant-ticks that are not in the use mark yet. No ant reads it.
    Count,
    /// One more than the day on which a dig last bared surface here; 0 if none did (spec 08
    /// step 2). It does not fade.
    Dug,
}
pub const KINDS: usize = 8;
/// How many of them, from the first, are laid by walking.
pub const LAID: usize = 5;
impl Mark { pub const ALL: [Mark; KINDS] = [Mark::Trail, Mark::Home, Mark::Forager, Mark::Brood, Mark::Food, Mark::Use, Mark::Count, Mark::Dug]; }

pub type Cell = [i32; 3];
/// Part of a strip: an element that may be there, and the mm walked past it, times how much of
/// its width lies in the strip.
#[derive(Clone, Copy, Debug)]
pub struct Dab { pub cell: Cell, pub share: f32 }

/// For the observer, in steps (`Count`: in ant-ticks). What there is is `laid - gone - lost`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Tally {
    pub laid: u64,
    /// By decay. For `Count`: folded into the use mark.
    pub gone: u64,
    /// With the surface it was on.
    pub lost: u64,
    /// Never laid, because of the cap.
    pub refused: u64,
}

const NONE: u32 = u32::MAX;
type Slab = [u32; 64];
/// 4x4x4 elements.
#[derive(Clone, Copy)]
struct Brick {
    /// Which of them have surface.
    surface: u64,
    /// By kind, where its values are; `NONE` if all are 0.
    slab: [u32; KINDS],
}
impl Brick { fn is_blank(&self) -> bool { self.slab == [NONE; KINDS] } }

/// The cap in steps, the ticks between decay passes, and what a pass leaves, in 2^-32.
#[derive(Clone, Copy)]
struct Rule { cap: u32, pass: u64, keep: u64 }
/// Passes to a decay time at least (step 15). With fewer, a mark that is being laid is too strong
/// on average, by 22% at a pass every 1.6 decay times, and goes up and down between passes.
const PASSES: f64 = 20.0;

pub struct Marks {
    /// `FIELD_RES` in mm and in voxels.
    h: f32,
    per: i32,
    /// Bricks along each axis.
    n: Vox,
    strip: f32,
    /// By kind. `None`: a value is missing in the registry.
    rule: [Option<Rule>; LAID],
    least: u32,
    /// What a day leaves of the use mark, and what it makes of one ant-tick, both in 2^-32.
    fold: (u64, u64),
    day_ticks: u64,
    /// A brick that has values has all its 26 neighbours here too, those without surface
    /// included. So where one is missing, everything within reach of a reading is 0.
    dir: Directory,
    bricks: Pool<Brick>,
    slabs: Pool<Slab>,
    pub tally: [Tally; KINDS],
}

#[inline(always)] fn brick_of(c: Cell) -> (Vox, usize) { ([c[0] >> 2, c[1] >> 2, c[2] >> 2], (c[0] & 3 | (c[1] & 3) << 2 | (c[2] & 3) << 4) as usize) }
const FACES: [Vox; 6] = [[-1, 0, 0], [1, 0, 0], [0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1]];
#[inline] fn plus(a: Vox, b: Vox) -> Vox { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
#[inline] fn around(b: Vox) -> impl Iterator<Item = Vox> { (0..27).map(move |k| plus(b, [k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1])) }
/// The largest whole number not above `x`; the standard library's is a call on x86-64.
#[inline(always)] fn floor(x: f32) -> i32 { let i = x as i32; i - (x < i as f32) as i32 }
/// `x` in 2^-32, to a whole number without bias.
#[inline] fn whole(x: u64, dice: u64) -> u64 { (x >> 32) + ((dice as u32 as u64) < x & 0xFFFF_FFFF) as u64 }
fn part(x: f64) -> u64 { (x * (1u64 << 32) as f64) as u64 }

/// The open voxels of a brick of the store that share a face with a solid one in the world.
fn open_at_solid(s: &Store, b: Vox) -> Bits {
    let g = s.brick_grid();
    let bits = |b: Vox| if (0..3).all(|k| b[k] >= 0 && b[k] < g[k]) { s.solid_bits(b) } else { [0; 8] };
    let here = bits(b);
    let [left, right, front, back, below, above] = FACES.map(|f| bits(plus(b, f)));
    const LOW: u64 = 0x0101_0101_0101_0101;
    std::array::from_fn(|z| {
        let w = here[z];
        let near = (w & !(LOW << 7)) << 1 | left[z] >> 7 & LOW | (w & !LOW) >> 1 | (right[z] & LOW) << 7 | w << 8 | front[z] >> 56 | w >> 8 | back[z] << 56
            | if z > 0 { here[z - 1] } else { below[7] } | if z < 7 { here[z + 1] } else { above[0] };
        !w & near
    })
}

impl Marks {
    pub fn new(shape: &Shape, p: &Params) -> Marks {
        let per = (p.field_res * shape.res.per_mm() as f64).round() as i32;
        assert!(per >= 1 && per as f64 == p.field_res * shape.res.per_mm() as f64, "FIELD_RES is a whole number of voxels");
        let n = shape.n.map(|n| (n as usize).div_ceil(4 * per as usize) as i32);
        let steps = |x: f64| ((x / STEP).round() as u64).min(u32::MAX as u64) as u32;
        let ticks = |s: f64| (s / TICK).round() as u64;
        let rule = |cap: f64, tau: f64| (!cap.is_nan() && !tau.is_nan()).then(|| {
            let pass = ticks(p.decay_pass.min(tau / PASSES)).max(1);
            Rule { cap: steps(cap), pass, keep: part(libm::exp(-(pass as f64) * TICK / tau)).min(u32::MAX as u64) }
        });
        let day = ticks(p.day_seconds);
        let keep = libm::exp(-1.0 / p.use_tau);
        Marks {
            h: p.field_res as f32, per, n, strip: p.mark_strip_w as f32,
            // Document 18 gives the forager mark no cap: it has the format's.
            rule: [rule(p.trail_max, p.trail_evap), rule(p.home_max, p.home_evap), rule(f64::MAX, p.forager_mark_tau), rule(p.junction_max, p.junction_mark_tau), rule(p.junction_max, p.junction_mark_tau)],
            least: steps(p.field_eps),
            // So that one ant who is always there makes, in the end, 1 over the element's area.
            fold: (part(keep), part((1.0 - keep) / (p.field_res * p.field_res * day as f64 * STEP))),
            day_ticks: day,
            dir: Directory::new(n.map(|n| n * 8), NONE), bricks: Pool::default(), slabs: Pool::default(), tally: Default::default(),
        }
    }
    #[inline(always)] fn holds(&self, b: Vox) -> bool { let n = self.n; (b[0] as u32) < n[0] as u32 && (b[1] as u32) < n[1] as u32 && (b[2] as u32) < n[2] as u32 }
    #[inline(always)] fn find(&self, b: Vox) -> Option<&Brick> { if !self.holds(b) { return None; } match self.dir.brick(b) { NONE => None, i => Some(&self.bricks[i]) } }
    #[inline(always)] fn cell(&self, p: P) -> Cell { p.map(|x| floor(x / self.h)) }
    #[inline(always)] fn middle(&self, c: Cell) -> P { c.map(|c| (c as f32 + 0.5) * self.h) }
    /// The value at an element, in steps.
    pub fn value(&self, c: Cell, m: Mark) -> u32 { let (b, i) = brick_of(c); self.find(b).map_or(0, |b| match b.slab[m as usize] { NONE => 0, s => self.slabs[s][i] }) }

    /// Which elements of a brick have surface.
    fn surface(&self, s: &Store, b: Vox) -> u64 {
        let wide = 4 * self.per;
        let lo = b.map(|c| c * wide);
        let g = s.brick_grid();
        let ends = |k: usize| lo[k] >> 3..=((lo[k] + wide - 1) >> 3).min(g[k] - 1);
        let mut m = 0;
        for z in ends(2) { for y in ends(1) { for x in ends(0) {
            for (k, w) in open_at_solid(s, [x, y, z]).into_iter().enumerate() {
                let mut w = w;
                while w != 0 {
                    let i = w.trailing_zeros() as i32;
                    w &= w - 1;
                    let v = [x * 8 + (i & 7) - lo[0], y * 8 + (i >> 3) - lo[1], z * 8 + k as i32 - lo[2]];
                    if v.iter().all(|c| *c >= 0 && *c < wide) { let c = v.map(|c| c / self.per); m |= 1 << (c[0] | c[1] << 2 | c[2] << 4); }
                }
            }
        }}}
        m
    }
    /// The number of a brick, made if need be. Must lie in the world.
    fn ensure(&mut self, s: &Store, b: Vox) -> u32 {
        let i = self.dir.brick(b);
        if i != NONE { return i; }
        let i = self.bricks.take(Brick { surface: self.surface(s, b), slab: [NONE; KINDS] });
        self.dir.set(b, i);
        i
    }
    fn is_surface(&mut self, s: &Store, c: Cell) -> bool {
        let (b, k) = brick_of(c);
        self.holds(b) && { let i = self.ensure(s, b); self.bricks[i].surface >> k & 1 == 1 }
    }
    /// The number of the values of one kind in a brick, made if need be.
    fn slab(&mut self, s: &Store, b: Vox, m: Mark) -> u32 {
        let i = self.ensure(s, b);
        let old = self.bricks[i].slab[m as usize];
        if old != NONE { return old; }
        if self.bricks[i].is_blank() { for c in around(b) { if self.holds(c) { self.ensure(s, c); } } }
        let new = self.slabs.take([0; 64]);
        self.bricks[i].slab[m as usize] = new;
        new
    }

    /// The strip she marks on her way from one stand to the next (steps 4 and 5), given where
    /// her foot was and is. An element she has passed altogether has had its whole length, in
    /// however many ticks and at whatever angle.
    pub fn strip(&self, f: &Field, from: P, to: P, up: P, out: &mut Vec<Dab>) {
        let d = sub(to, from);
        let dist = dot(d, d).sqrt();
        if dist < 1e-6 { return; }
        let way = mul(d, 1.0 / dist);
        let up = unit(madd(up, way, -dot(up, way)));
        let side = cross(up, way);
        let h = self.h;
        // The middle of an element is no farther than half its diagonal from the surface in it.
        let high = 0.87 * h;
        let mid = madd(from, d, 0.5);
        let wide = |k: usize| way[k].abs() * (dist + h) * 0.5 + side[k].abs() * (self.strip + h) * 0.5 + up[k].abs() * high;
        let lo: Cell = [0, 1, 2].map(|k| -floor(0.5 - (mid[k] - wide(k)) / h));
        let hi: Cell = [0, 1, 2].map(|k| floor((mid[k] + wide(k)) / h - 0.5));
        let (zero, half, all) = (F4::all(0.0), F4::all(h * 0.5), F4::all);
        let least = |a: F4, b: F4| a.less(b).pick(a, b);
        let from4 = F4::of([0.0, h, 2.0 * h, 3.0 * h]);
        let mut z = lo[2];
        while z <= hi[2] {
            let mut y = lo[1];
            while y <= hi[1] {
                let mut x = lo[0];
                while x <= hi[0] {
                    // Four in a row: along her way, across it, and above the surface.
                    let r = sub(self.middle([x, y, z]), from);
                    let on = |a: P| all(dot(r, a)) + from4 * all(a[0]);
                    let (u, l, n) = (on(way), on(side), on(up));
                    let l = l.less(zero).pick(zero - l, l);
                    let begins = u - half;
                    let past = least(all(dist), u + half) - zero.less(begins).pick(begins, zero);
                    let over = least(least(all((self.strip + h) * 0.5) - l, all(h)), all(self.strip));
                    let mut in_it = zero.less(past).bits() & zero.less(over).bits() & n.less(all(high)).bits() & all(-high).less(n).bits();
                    if in_it != 0 {
                        let (n, share) = (n.get(), (past * over).get());
                        while in_it != 0 {
                            let k = in_it.trailing_zeros() as usize;
                            in_it &= in_it - 1;
                            let cell = [x + k as i32, y, z];
                            let (b, i) = brick_of(cell);
                            if self.find(b).is_some_and(|b| b.surface >> i & 1 == 0) { continue; }
                            // Below her surface there may be the ceiling of the gallery underneath.
                            if n[k] < -0.51 * h && dot(f.at(self.middle(cell)).1, up) <= 0.0 { continue; }
                            out.push(Dab { cell, share: share[k] / h });
                        }
                    }
                    x += 4;
                }
                y += 1;
            }
            z += 1;
        }
    }
    /// Lays marks along a strip, each so much per mm walked, up to its cap (step 11).
    pub fn lay(&mut self, s: &Store, dabs: &[Dab], per_mm: &[f32; LAID], key: u64) {
        let one = 1.0 / (self.strip as f64 * self.h as f64 * STEP);
        for (k, d) in dabs.iter().enumerate() {
            let (b, i) = brick_of(d.cell);
            if !self.holds(b) { continue; }
            let brick = self.ensure(s, b);
            if self.bricks[brick].surface >> i & 1 == 0 { continue; }
            for m in 0..LAID {
                if per_mm[m] <= 0.0 { continue; }
                let Rule { cap, .. } = self.rule[m].unwrap_or_else(|| panic!("{:?}: its decay time or its cap has no value yet (spec/parameters.toml)", Mark::ALL[m]));
                let add = whole(part(per_mm[m] as f64 * d.share as f64 * one), spread(key, (k * LAID + m) as u64));
                let mut at = self.bricks[brick].slab[m];
                if at == NONE { at = self.slab(s, b, Mark::ALL[m]); }
                let v = &mut self.slabs[at][i];
                let took = add.min((cap - (*v).min(cap)) as u64);
                *v += took as u32;
                self.tally[m].laid += took;
                self.tally[m].refused += add - took;
            }
        }
    }
    /// So many ticks of one ant whose foot is here (spec 07 step 1): they count for the element
    /// under her middle bead, or the nearest to it that there is.
    pub fn count(&mut self, s: &Store, foot: P, up: P, ticks: u64) {
        if ticks == 0 { return; }
        // The surface runs between voxels. A tenth of a mm above it is in the open one.
        let c = self.cell(madd(foot, up, 0.1));
        let here = if self.is_surface(s, c) { Some(c) } else {
            let far = |c: &Cell| { let d = sub(self.middle(*c), foot); dot(d, d) };
            let mut near: Vec<(f32, Cell)> = around(c).map(|c| (far(&c), c)).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            near.into_iter().map(|x| x.1).find(|c| self.is_surface(s, *c))
        };
        let t = Mark::Count as usize;
        self.tally[t].laid += ticks;
        let Some(c) = here else { self.tally[t].lost += ticks; return };
        let (b, i) = brick_of(c);
        let at = self.slab(s, b, Mark::Count);
        let v = &mut self.slabs[at][i];
        *v = v.checked_add(ticks as u32).expect("no element sees so many ants in a day");
    }

    /// The density at a point on a surface, per mm2: between the elements around it, by how near
    /// they are, those that have no surface left out. It is taken half an element above the
    /// surface: on level ground the middle of an element is never farther from there than an
    /// element, wherever between two voxels the ground lies. (Tried first: standing height,
    /// 0.47 mm. In elements of 0.5 mm it found none here and there on a slope.)
    #[inline] pub fn read(&self, foot: P, up: P, m: Mark) -> f32 {
        let q = madd(foot, up, self.h * 0.5).map(|x| x / self.h - 0.5);
        let lo = q.map(floor);
        let t = [q[0] - lo[0] as f32, q[1] - lo[1] as f32, q[2] - lo[2] as f32];
        // Along each axis: which brick and which place in it, for the one below and the one above; and how much
        // each counts.
        let at = |k: usize, up: i32| ((lo[k] + up) >> 2, (((lo[k] + up) & 3) as usize) << (2 * k));
        let [x, y, z] = [0, 1, 2].map(|k| [at(k, 0), at(k, 1)]);
        let [wx, wy, wz] = t.map(|t| [1.0 - t, t]);
        let (mut sum, mut all) = (0.0, 0.0);
        let mut add = |b: Option<&Brick>, i: usize, w: f32| {
            let Some(b) = b else { return };
            if b.surface >> i & 1 == 0 { return; }
            all += w;
            if b.slab[m as usize] != NONE { sum += w * self.slabs[b.slab[m as usize]][i] as f32; }
        };
        // Two in five times all eight are in one brick.
        if x[0].0 == x[1].0 && y[0].0 == y[1].0 && z[0].0 == z[1].0 {
            let b = self.find([x[0].0, y[0].0, z[0].0]);
            if b.map_or(true, |b| b.slab[m as usize] == NONE) { return 0.0; }
            for k in 0..8 { let (u, v, w) = (k & 1, k >> 1 & 1, k >> 2); add(b, x[u].1 | y[v].1 | z[w].1, wx[u] * wy[v] * wz[w]); }
        } else {
            let mut last = ([x[0].0, y[0].0, z[0].0], self.find([x[0].0, y[0].0, z[0].0]));
            for k in 0..8 {
                let (u, v, w) = (k & 1, k >> 1 & 1, k >> 2);
                let b = [x[u].0, y[v].0, z[w].0];
                if b != last.0 { last = (b, self.find(b)); }
                add(last.1, x[u].1 | y[v].1 | z[w].1, wx[u] * wy[v] * wz[w]);
            }
        }
        if sum > 0.0 { sum / all * STEP as f32 } else { 0.0 }
    }

    /// The ground has changed (step 19): what lay on surface that is gone goes with it, and new
    /// surface starts at 0. `dug`: the day, if it was dug.
    pub fn changed(&mut self, s: &Store, flips: &[Flip], dug: Option<u32>) {
        let is = |v: Vox| flips.iter().any(|f| f.at == v);
        let cell = |v: Vox| v.map(|c| c.div_euclid(self.per));
        let mut cells: Vec<Cell> = vec![];
        let mut bared: Vec<Cell> = vec![];
        for f in flips {
            cells.push(cell(f.at));
            let solid = s.is_solid(f.at);
            for way in FACES {
                let w = plus(f.at, way);
                if !s.shape.holds(w) { continue; }
                cells.push(cell(w));
                // A face between the two, now, was not there before. If both have changed it is
                // counted from the solid one.
                if s.is_solid(w) != solid && (solid || !is(w)) { bared.push(cell(if solid { w } else { f.at })); }
            }
        }
        cells.sort_unstable();
        cells.dedup();
        for c in cells {
            let (b, i) = brick_of(c);
            let new = bared.iter().filter(|x| **x == c).count() as u64;
            if dug.is_some() && new > 0 { self.slab(s, b, Mark::Dug); }
            let k = self.dir.brick(b);
            if k == NONE { continue; }
            let all = self.faces(s, c);
            let brick = &mut self.bricks[k];
            brick.surface = brick.surface & !(1 << i) | ((all > 0) as u64) << i;
            for (m, at) in brick.slab.into_iter().enumerate() {
                if at == NONE { continue; }
                let v = &mut self.slabs[at][i];
                if m == Mark::Dug as usize {
                    if new == all { *v = 0; }
                    if let (Some(day), true) = (dug, new > 0) { *v = day + 1; }
                    continue;
                }
                let left = if all == 0 { 0 } else { (*v as u64 * (all - new) / all) as u32 };
                self.tally[m].lost += (*v - left) as u64;
                *v = left;
            }
        }
    }
    /// How many faces between open and solid an element has.
    fn faces(&self, s: &Store, c: Cell) -> u64 {
        let mut n = 0;
        for z in 0..self.per { for y in 0..self.per { for x in 0..self.per {
            let v = plus(c.map(|c| c * self.per), [x, y, z]);
            if !s.is_solid(v) { n += FACES.iter().filter(|f| { let w = plus(v, **f); s.shape.holds(w) && s.is_solid(w) }).count() as u64; }
        }}}
        n
    }

    /// What is due when this tick begins: decay (step 15), or the day's use. The use mark needs
    /// every ant counted up to now (`is_day`).
    pub fn is_day(&self, tick: u64) -> bool { tick % self.day_ticks == 0 }
    pub fn day(&self, tick: u64) -> u32 { (tick / self.day_ticks) as u32 }
    pub fn on(&mut self, seed: u64, tick: u64) {
        let due: [bool; LAID] = std::array::from_fn(|m| self.rule[m].is_some_and(|r| tick % r.pass == 0));
        if due != [false; LAID] { self.decay(seed, tick, due); }
        if self.is_day(tick) { self.use_of_the_day(seed, tick); }
    }
    /// The bricks there are and their numbers; the order is that of their places.
    fn all(&self) -> Vec<(Vox, u32)> { self.dir.set_bricks().map(|b| (b, self.dir.brick(b))).collect() }
    fn key(&self, seed: u64, tick: u64, b: Vox, m: usize) -> u64 { draw(seed, tick, ((b[2] * self.n[1] + b[1]) * self.n[0] + b[0]) as u32, Stream::Decay, m as u32) }
    /// Ticks between two decay passes of a mark.
    pub fn pass(&self, m: Mark) -> u64 { self.rule[m as usize].unwrap().pass }
    fn decay(&mut self, seed: u64, tick: u64, due: [bool; LAID]) {
        for (b, i) in self.all() {
            for m in 0..LAID {
                let at = self.bricks[i].slab[m];
                if at == NONE || !due[m] { continue; }
                let (key, Rule { keep, .. }) = (self.key(seed, tick, b, m), self.rule[m].unwrap());
                let (mut gone, mut any) = (0u64, 0);
                for (k, v) in self.slabs[at].iter_mut().enumerate() {
                    if *v == 0 { continue; }
                    let mut left = whole(*v as u64 * keep, spread(key, k as u64)) as u32;
                    if left < self.least { left = 0; }
                    gone += (*v - left) as u64;
                    any |= left;
                    *v = left;
                }
                self.tally[m].gone += gone;
                if any == 0 { self.free(i, m); }
            }
        }
    }
    fn free(&mut self, brick: u32, m: usize) { self.slabs.give_back(self.bricks[brick].slab[m]); self.bricks[brick].slab[m] = NONE; }
    /// The use mark ends by rounding, not at `FIELD_EPS`: what passes an element in a day is
    /// mostly less.
    fn use_of_the_day(&mut self, seed: u64, tick: u64) {
        let (used, counted) = (Mark::Use as usize, Mark::Count as usize);
        let all = self.all();
        for (b, i) in &all {
            let slab = self.bricks[*i].slab;
            if slab[used] == NONE && slab[counted] == NONE { continue; }
            let to = self.slab_there(*i, used);
            let key = self.key(seed, tick, *b, used);
            let mut any = 0;
            for k in 0..64 {
                let v = self.slabs[to][k] as u64;
                let c = if slab[counted] == NONE { 0 } else { self.slabs[slab[counted]][k] as u64 };
                if v | c == 0 { continue; }
                let left = whole(v * self.fold.0, spread(key, k as u64));
                let new = whole(c * self.fold.1, spread(key, 64 + k as u64));
                self.tally[used].gone += v - left;
                self.tally[used].laid += new;
                self.tally[counted].gone += c;
                self.slabs[to][k] = (left + new) as u32;
                any |= left + new;
            }
            if any == 0 { self.free(*i, used); }
            if slab[counted] != NONE { self.free(*i, counted); }
        }
        // Once a day, bricks that nothing needs any more are given back.
        for (b, i) in all {
            if !around(b).any(|c| self.find(c).is_some_and(|b| !b.is_blank())) { self.dir.set(b, NONE); self.bricks.give_back(i); }
        }
    }
    /// As `slab`, for a brick that has values, so that its neighbours are there.
    fn slab_there(&mut self, brick: u32, m: usize) -> u32 {
        if self.bricks[brick].slab[m] == NONE { self.bricks[brick].slab[m] = self.slabs.take([0; 64]); }
        self.bricks[brick].slab[m]
    }

    /// Every value that is not 0, in an order that depends on nothing else.
    fn values(&self) -> impl Iterator<Item = (Cell, usize, u32)> + '_ {
        self.dir.set_bricks().flat_map(move |b| {
            let slab = self.bricks[self.dir.brick(b)].slab;
            (0..KINDS).filter(move |m| slab[*m] != NONE).flat_map(move |m| {
                self.slabs[slab[m]].iter().enumerate().filter(|(_, v)| **v > 0).map(move |(i, v)| { let i = i as i32; (plus(b.map(|c| c * 4), [i & 3, i >> 2 & 3, i >> 4]), m, *v) })
            })
        })
    }
    pub fn of(&self, m: Mark) -> impl Iterator<Item = (Cell, u32)> + '_ { self.values().filter(move |x| x.1 == m as usize).map(|x| (x.0, x.2)) }
    /// Not which bricks there are: that says nothing about the marks.
    pub fn hash(&self, h: &mut Hash) {
        for (c, m, v) in self.values() { h.add(c[0] as u64 | (c[1] as u64) << 21 | (c[2] as u64) << 42); h.add((m as u64) << 32 | v as u64); }
        h.add(u64::MAX);
    }
    /// The accounts close (T-INV-14), marks lie on surface alone, and nothing is missing that a
    /// reading would need.
    pub fn check(&self, s: &Store) -> Result<(), String> {
        let mut sum = [0u64; KINDS];
        for (c, m, v) in self.values() {
            sum[m] += v as u64;
            let (b, i) = brick_of(c);
            if self.find(b).unwrap().surface >> i & 1 == 0 { return Err(format!("{:?} at {c:?}, where there is no surface", Mark::ALL[m])); }
        }
        for m in 0..Mark::Dug as usize {
            let t = self.tally[m];
            if t.laid != sum[m] + t.gone + t.lost { return Err(format!("{:?} is astray: {t:?}, and there is {}", Mark::ALL[m], sum[m])); }
        }
        for (b, i) in self.all() {
            let brick = &self.bricks[i];
            if brick.surface != self.surface(s, b) { return Err(format!("brick {b:?}: surface {:x}, should be {:x}", brick.surface, self.surface(s, b))); }
            if !brick.is_blank() && around(b).any(|c| self.holds(c) && self.dir.brick(c) == NONE) { return Err(format!("brick {b:?} lacks a neighbour")); }
        }
        Ok(())
    }
    pub fn bytes(&self) -> usize { self.dir.bytes() + self.bricks.bytes() + self.slabs.bytes() }
    pub fn bricks(&self) -> usize { self.bricks.used() }
}
