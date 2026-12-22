//! Worlds made to walk in, shared by the tests (`tests/walking.rs`) and the gates
//! (`examples/gates_walk.rs`). Everything in mm; `place` shifts what is dug against the grid
//! of voxels by a part of a voxel along each axis.
#![allow(dead_code)]
use formica_core::{draw::*, field::*, nest, params::*, store::*, units::Res, vec::P, walk::*};

pub const BAND: f64 = 1.2;
pub const QUEEN_BAND: f64 = 2.4;
pub const DT: f64 = 1.0 / 60.0;
pub type Q = [f64; 3];
pub fn dot3(a: Q, b: Q) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }

pub struct Fix { pub s: Store, pub f: Field, pub c: Q }
impl Fix {
    pub fn put(&self, p: Q) -> P { [0, 1, 2].map(|k| (p[k] + self.c[k]) as f32) }
    pub fn from(&self, p: P) -> Q { [0, 1, 2].map(|k| p[k] as f64 - self.c[k]) }
}
/// The placement of the founding cavity in every real run: on the middle of a voxel.
pub const CENTRED: u64 = u64::MAX;
/// Not shifted: walls at whole mm lie on the faces of voxels, so what is built is what was declared.
pub const FACES: u64 = u64::MAX - 1;
/// The part of a voxel a fixture is shifted by.
fn shift(res: Res, place: u64) -> Q { if place == FACES { [0.0; 3] } else if place == CENTRED { [res.mm() / 2.0; 3] } else { [0, 1, 2].map(|k| res.mm() * share(spread(place + 77, k))) } }

/// Opens what `inside` says, in a block of soil 64 x 48 mm wide and 40 deep with its origin in
/// the middle of it, or in the middle of its top if `top`.
pub fn dug(res: Res, place: u64, top: bool, band: f64, lo: Q, hi: Q, inside: impl Fn(Q) -> bool) -> Fix {
    let shape = Shape::new(res, [64, 48], 40, 8, None);
    let mut s = Store::new(shape, 1.0);
    let j = shift(res, place);
    let c = [32.0 + j[0], 24.0 + j[1], if top { 40.0 } else { 20.0 + j[2] }];
    nest::open(&mut s, [0, 1, 2].map(|k| lo[k] + c[k] - 1.0), [0, 1, 2].map(|k| hi[k] + c[k] + 1.0), |p| inside([p[0] - c[0], p[1] - c[1], p[2] - c[2]]));
    let f = Field::new(&s, band, 1);
    Fix { s, f, c }
}

/// `dug` in the middle of the soil; with glass across y, whose faces are faces of voxels.
pub fn dug_at(res: Res, place: u64, glass: bool, lo: Q, hi: Q, inside: impl Fn(Q) -> bool) -> Fix {
    let mut s = Store::new(Shape::new(res, [64, 48], 40, 8, None), 1.0);
    let j = shift(res, place);
    let c = [32.0 + j[0], if glass { 24.0 } else { 24.0 + j[1] }, 20.0 + j[2]];
    nest::open(&mut s, [0, 1, 2].map(|k| lo[k] + c[k] - 1.0), [0, 1, 2].map(|k| hi[k] + c[k] + 1.0), |p| inside([p[0] - c[0], p[1] - c[1], p[2] - c[2]]));
    let f = Field::new(&s, BAND, 1);
    Fix { s, f, c }
}

/// The founding cavity itself, where every run has it.
pub fn founding(p: &Params, res: Res, band: f64) -> Fix {
    let mut s = Store::new(Shape::new(res, [64, 48], 40, 8, None), 1.0);
    let axis = nest::founding(&mut s, p);
    let f = Field::new(&s, band, 1);
    Fix { s, f, c: [axis[0], axis[1], 40.0] }
}

/// The review's movement tests (`docs/review-2026-12-22/evidence/results/S-body-pose.txt`).
#[derive(Clone, Copy)]
pub enum Case {
    Bend,
    DeadEnd,
    /// Placed in a straight tunnel of this width: passes 4 mm of it.
    In(f64),
    /// Has to find it from a chamber.
    Gap(f64),
    Chamber,
    Queen,
}
#[derive(Clone, Copy)]
pub struct Row { pub case: Case, pub up: bool, pub rough: bool, pub text: &'static str }

pub fn build(c: Row, res: Res, place: u64) -> Fix {
    let h = res.mm();
    let up = if c.up { h / 2.0 } else { 0.0 };
    // A rough wall is moved in or out by up to half a voxel, separately at every voxel.
    let r2 = move |p: Q, d: f64| {
        let key = p.iter().fold(place.wrapping_add(1), |k, x| spread(k, (x * 1024.0).round() as i64 as u64));
        (d / 2.0 + up + if c.rough { h * (share(key) - 0.5) } else { 0.0 }).powi(2)
    };
    let ground = |f: &dyn Fn(Q) -> bool, top, band, lo, hi| dug(res, place, top, band, lo, hi, f);
    if place == CENTRED {
        return founding(&Params::default(), res, if matches!(c.case, Case::Queen) { QUEEN_BAND } else { BAND });
    }
    match c.case {
        Case::Bend => ground(&|p| (p[1] * p[1] + p[2] * p[2] <= r2(p, 1.7) && p[0] > -1.0 && p[0] < 14.85 + up)
            || ((p[0] - 14.0).powi(2) + p[2] * p[2] <= r2(p, 1.7) && p[1] > -0.85 - up && p[1] < 14.0), false, BAND, [-2.0, -2.0, -2.0], [16.0, 15.0, 2.0]),
        Case::DeadEnd => ground(&|p| p[1] * p[1] + p[2] * p[2] <= r2(p, 1.7) && p[0] > -1.0 && p[0] < 14.0, false, BAND, [-2.0, -2.0, -2.0], [15.0, 2.0, 2.0]),
        Case::In(d) | Case::Gap(d) => ground(&|p| dot3(p, p) <= 9.0 || (p[1] * p[1] + p[2] * p[2] <= r2(p, d) && p[0] > 0.0 && p[0] < 12.0), false, BAND, [-4.0, -4.0, -4.0], [13.0, 4.0, 4.0]),
        Case::Chamber | Case::Queen => ground(&|p| (p[0] / (8.0 + up)).powi(2) + (p[1] / (8.0 + up)).powi(2) + ((p[2] + 25.0) / (3.0 + up)).powi(2) <= 1.0
            || (p[0] * p[0] + p[1] * p[1] <= (1.5 + up).powi(2) && p[2] > -25.0), true, if matches!(c.case, Case::Queen) { QUEEN_BAND } else { BAND }, [-9.0, -9.0, -29.0], [9.0, 9.0, 0.0]),
    }
}

/// One ant on her own, walking at random (spec 16 steps 6, 7 and 15).
pub struct Ant { pub pose: Pose, pub who: u32, pub blocked: u64, pub ticks: u64 }
impl Ant {
    /// At the surface nearest to a place, heading there or, if that does not fit, in one of 200
    /// drawn directions. None if she fits in none.
    pub fn put(f: &Field, b: &Body, at: P, way: Option<P>, seed: u64, who: u32) -> Option<Ant> {
        for n in 0..200 {
            let any = [0, 1, 2].map(|k| normal(draw(seed, 0, who, Stream::Blocked, 10 + 3 * n + k)) as f32);
            let s = f.stand(at, if n == 0 { way.unwrap_or(any) } else { any }, b.r);
            let pose = f.pose(b, s);
            if f.fits(b, &pose) { return Some(Ant { pose, who, blocked: 0, ticks: 0 }); }
        }
        None
    }
    pub fn tick(&mut self, f: &Field, b: &Body, p: &Params, seed: u64, dt: f64, slow: impl Fn(&Stand) -> f32) -> Went {
        self.ticks += 1;
        let turn = p.wander * dt.sqrt() * normal(draw(seed, self.ticks, self.who, Stream::Wander, 0));
        let dist = (p.speed * dt) as f32 * slow(&self.pose.middle);
        let (pose, went) = f.advance(b, self.pose.middle, turn as f32, dist, || (std::f64::consts::PI * (0.5 + share(draw(seed, self.ticks, self.who, Stream::Blocked, 0)))) as f32);
        self.pose = pose;
        self.blocked += (went != Went::On) as u64;
        went
    }
}

/// 40 ants in one placement of the grid: when each reached the goal, and the largest share of
/// ticks one of them was blocked.
pub fn walkers(c: Row, res: Res, place: u64) -> (Vec<Option<f64>>, f64) {
    let p = Params::default();
    let fix = build(c, res, place);
    let b = if matches!(c.case, Case::Queen) { Body::queen(&p, res) } else { Body::worker(&p, res) };
    let (from, way, secs): (Q, Option<P>, f64) = match c.case {
        Case::Bend => ([4.0, 0.0, 0.0], None, 30.0),
        Case::DeadEnd => ([12.0, 0.0, 0.0], Some([1.0, 0.0, 0.0]), 30.0),
        Case::In(_) => ([5.0, 0.0, 0.0], Some([1.0, 0.0, 0.0]), 5.0),
        Case::Gap(_) => ([0.1, 0.2, -2.0], None, 30.0),
        Case::Chamber => ([0.1, 0.2, -27.0], None, 100.0),
        Case::Queen => ([0.1, 0.2, -26.5], None, 100.0),
    };
    let there = |q: Q| match c.case { Case::Bend => q[1] > 8.0, Case::DeadEnd => q[0] < 2.0, Case::In(_) => q[0] > 9.0, Case::Gap(_) => q[0] > 6.0, Case::Chamber => q[2] > -0.5, Case::Queen => q[2] > 0.5 };
    let mut worst = 0.0f64;
    let out = (0..40).map(|who| {
        let Some(mut a) = Ant::put(&fix.f, &b, fix.put(from), way, place, who) else { worst = 1.0; return None };
        let mut t = None;
        for k in 0..(secs / DT) as u64 {
            a.tick(&fix.f, &b, &p, place, DT, |_| 1.0);
            assert!(fix.f.fits(&b, &a.pose), "a pose that does not fit");
            if there(fix.from(a.pose.middle.at)) { t = Some(k as f64 * DT); break; }
        }
        worst = worst.max(a.blocked as f64 / a.ticks as f64);
        t
    }).collect();
    (out, worst)
}

/// Runs jobs on all cores, results in the order of the jobs.
pub fn side_by_side<J: Copy + Send + Sync, R: Send>(jobs: &[J], f: impl Fn(J) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut done: Vec<(usize, R)> = std::thread::scope(|s| {
        let t: Vec<_> = (0..threads).map(|_| s.spawn(|| {
            let mut out = vec![];
            loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if k >= jobs.len() { return out; }
                out.push((k, f(jobs[k])));
            }
        })).collect();
        t.into_iter().flat_map(|x| x.join().unwrap()).collect()
    });
    done.sort_by_key(|x| x.0);
    done.into_iter().map(|x| x.1).collect()
}
