// Spoil that settles with no ants but bodies put there by hand: for tests/settling.rs and the gate.
use formica_core::{draw::*, edit::*, nest, params::*, settle::*, store::*, units::*};

pub struct Bare { pub s: Store, pub loose: Settling, pub bodies: Vec<(u32, [f64; 3])>, pub moved: bool, pub moves: u64, pub full: u64, n: u64 }
struct View<'a> { s: &'a mut Store, bodies: &'a [(u32, [f64; 3])], moved: bool }
/// Three balls of 0.47 mm along 1.6 mm of x, as the review's script had her.
fn is_in(s: &Store, body: [f64; 3], v: Vox) -> bool {
    let m = s.shape.res.middle(v).map(|x| x as f64 / FINE as f64);
    [-0.8, 0.0, 0.8].iter().any(|x| (m[0] - body[0] - x).powi(2) + (m[1] - body[1]).powi(2) + (m[2] - body[2]).powi(2) < 0.47 * 0.47)
}
impl Ground for View<'_> {
    fn store(&self) -> &Store { self.s }
    fn in_way(&self, v: Vox, who: &mut Vec<u32>) {
        who.extend(self.bodies.iter().filter(|b| is_in(self.s, b.1, v)).map(|b| b.0));
    }
    fn has_moved(&self, _: u32) -> bool { self.moved }
    fn shift(&mut self, from: Vox, to: Vox) -> Result<Vec<Flip>, Vec<u32>> { Ok(self.s.shift(from, to).0.flips) }
}
impl Bare {
    pub fn new(res: Res, arena: i32, soil: i32, air: i32, bulk: f64, repose: f64) -> Bare {
        let s = Store::new(Shape::new(res, [arena, arena], soil, air, None), bulk);
        Bare { loose: Settling::new(&s, Params::default().settle_reach, repose), s, bodies: vec![], moved: true, moves: 0, full: 0, n: 0 }
    }
    pub fn open(&mut self, lo: [f64; 3], hi: [f64; 3], inside: impl Fn([f64; 3]) -> bool) { nest::open(&mut self.s, lo, hi, inside); }
    pub fn settle(&mut self) -> u64 { self.settle_at_most(Params::default().settle_max as u64) }
    pub fn settle_at_most(&mut self, most: u64) -> u64 {
        let Bare { s, loose, bodies, moved, .. } = self;
        self.n += 1;
        let done = loose.settle(&mut View { s, bodies, moved: *moved }, most, spread(17, self.n));
        self.moves += done.moves;
        self.full += done.full as u64;
        done.moves
    }
    /// Until nothing moves in a tick.
    pub fn rest(&mut self) -> u64 { let mut all = 0; loop { let n = self.settle(); if n == 0 { return all; } all += n; } }
    /// Without settling. False if it was refused.
    pub fn drop(&mut self, p: [f64; 3]) -> bool {
        self.n += 1;
        let Ok(plan) = self.s.plan_drop(fine(p), spread(18, self.n), |v| !self.bodies.iter().any(|b| is_in(&self.s, b.1, v))) else { return false };
        self.done(&plan)
    }
    pub fn dig(&mut self, p: [f64; 3]) -> bool {
        self.n += 1;
        let Ok(plan) = self.s.plan_dig(fine(p), spread(18, self.n)) else { return false };
        self.done(&plan)
    }
    fn done(&mut self, plan: &Plan) -> bool {
        let flips = self.s.carry_out(plan).flips;
        self.loose.changed(&self.s, &plan.places.iter().map(|p| p.0).collect::<Vec<_>>(), &flips);
        true
    }
    /// Nothing that could move is forgotten.
    pub fn check(&mut self) -> Result<(), String> { let Bare { s, loose, bodies, moved, .. } = self; loose.check(&View { s, bodies, moved: *moved }) }
    /// Loose spoil, whole or crumbs, with nothing solid under it.
    pub fn hanging(&self) -> usize {
        self.s.changed_bricks().flat_map(|b| (0..512).map(move |k| [b[0] * 8 + (k & 7), b[1] * 8 + (k >> 3 & 7), b[2] * 8 + (k >> 6)]))
            .filter(|v| match self.s.material(*v) { Some(Material::Spoil) => true, Some(Material::Air) => self.s.held(*v).spoil > 0, _ => false } && !self.s.is_solid([v[0], v[1], v[2] - 1])).count()
    }
}

/// A heap from pellets let go at one point 30 mm up. The slope of its flank in degrees, its
/// height, its number of moves per pellet, and how far its middle lies from where they fell.
pub struct Heap { pub slope: f64, pub height: f64, pub moves: f64, pub off: f64 }
pub fn heap(res: Res, repose: f64, bulk: f64, pellets: u32) -> Heap {
    let mut b = Bare::new(res, 64, 8, 40, bulk, repose);
    for _ in 0..pellets { assert!(b.drop([32.01, 32.01, 38.0])); b.rest(); }
    assert_eq!((b.s.stock().spoil, b.loose.len(), b.hanging()), (pellets as i64 * PELLET as i64, 0, 0));
    let (mm, n) = (res.mm(), b.s.shape.n);
    let mut tops = vec![];
    let mut middle = [0.0; 2];
    for y in 0..n[1] { for x in 0..n[0] {
        let Some(z) = (b.s.shape.level..n[2]).rev().find(|z| b.s.is_solid([x, y, *z])) else { continue };
        // From the middle of the voxel they fell through.
        let (h, p) = ((z + 1 - b.s.shape.level) as f64 * mm, [x, y].map(|c| (c - 32 * res.per_mm()) as f64 * mm));
        tops.push((p[0].hypot(p[1]), h));
        for k in 0..2 { middle[k] += h * p[k]; }
    }}
    let height = tops.iter().map(|t| t.1).fold(0.0, f64::max);
    let volume: f64 = tops.iter().map(|t| t.1).sum();
    let flank: Vec<_> = tops.into_iter().filter(|t| t.1 > 0.15 * height && t.1 < 0.8 * height).collect();
    let mean = |f: fn(&(f64, f64)) -> f64| flank.iter().map(f).sum::<f64>() / flank.len() as f64;
    let (r, h) = (mean(|t| t.0), mean(|t| t.1));
    let fall = flank.iter().map(|t| (t.0 - r) * (t.1 - h)).sum::<f64>() / flank.iter().map(|t| (t.0 - r).powi(2)).sum::<f64>();
    Heap { slope: libm::atan(-fall).to_degrees(), height, moves: b.moves as f64 / pellets as f64, off: (middle[0] / volume).hypot(middle[1] / volume) }
}
