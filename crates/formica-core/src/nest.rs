//! Nests that are there when a world begins: the founding cavity (spec 01 steps 5 and 6) and
//! the voxel study's synthetic nest (docs/VOXEL-ENGINE-STUDY.md 2.2), which the fixtures of
//! phase 3's first steps and the gates of phase 1 use.
use crate::draw::spread;
use crate::field::Field;
use crate::params::Params;
use crate::store::*;

pub type P = [f64; 3];
fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn madd(a: P, b: P, s: f64) -> P { [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s] }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }

/// Opens every voxel between two corners whose middle satisfies `inside`, in mm.
pub fn open(s: &mut Store, lo: P, hi: P, inside: impl Fn(P) -> bool) {
    let (res, mm) = (s.shape.res, s.shape.res.mm());
    let grid = s.brick_grid();
    let l = [0, 1, 2].map(|k| ((lo[k] / (8.0 * mm)).floor() as i32).max(0));
    let h = [0, 1, 2].map(|k| ((hi[k] / (8.0 * mm)).floor() as i32).min(grid[k] - 1));
    for z in l[2]..=h[2] { for y in l[1]..=h[1] { for x in l[0]..=h[0] {
        let mut m: Bits = [0; 8];
        for i in 0..512 {
            let v = [x * 8 + (i & 7), y * 8 + (i >> 3 & 7), z * 8 + (i >> 6)];
            if inside(v.map(|c| (c as f64 + 0.5) / res.per_mm() as f64)) { m[(i >> 6) as usize] |= 1 << (i & 63); }
        }
        s.open_at_build([x, y, z], &m);
    }}}
}

/// Radius squared at which to cut a round shaft whose axis goes through the middle of a voxel:
/// rounded up by at most half a voxel, and by no more than makes it one voxel wider than declared
/// (as the circle of the same area; T-1-06). Lengths in voxels.
fn shaft_radius2(width: f64) -> f64 {
    let most = (width / 2.0 + 0.5) * (width / 2.0 + 0.5);
    let n = most.sqrt() as i64 + 1;
    let within = |k: i64| (-n..=n).flat_map(|i| (-n..=n).map(move |j| i * i + j * j)).filter(|d| *d <= k).count() as f64;
    let k = (0..=most as i64).rev().find(|k| 2.0 * (within(*k) / std::f64::consts::PI).sqrt() <= width + 1.0).unwrap_or(0);
    // Half way to the next whole number: no voxel's middle lies near the cut.
    k as f64 + 0.5
}
/// The founding cavity (spec 01 step 6): a chamber as declared, and a shaft from the ground into
/// it, rounded up as far as T-1-06 lets it be. The axis goes through the middle of the voxel at
/// the arena's centre: on a corner between voxels the queen does not fit 3 mm at 1 mm. Returns
/// the axis.
pub fn founding(s: &mut Store, p: &Params) -> [f64; 2] {
    let mm = s.shape.res.mm();
    let c = [0, 1].map(|k| (s.shape.n[k] as f64 + 1.0) * mm / 2.0);
    let (ground, depth) = (s.shape.level as f64 * mm, p.found_depth);
    let (a, h, r2) = (p.found_chamber_d / 2.0, p.found_chamber_h / 2.0, shaft_radius2(p.entrance_w / mm) * mm * mm);
    let m = a.max(r2.sqrt());
    open(s, [c[0] - m, c[1] - m, ground - depth - h], [c[0] + m, c[1] + m, ground], |p| {
        let q = [p[0] - c[0], p[1] - c[1], p[2] - ground + depth];
        let w = q[0] * q[0] + q[1] * q[1];
        w / (a * a) + q[2] * q[2] / (h * h) <= 1.0 || (q[2] > 0.0 && w <= r2)
    });
    c
}
/// Does a bead that needs this much room pass from the founding chamber to the ground? `f` must
/// reach farther than the bead is wide. A world that fails this does not run.
pub fn founding_passes(f: &Field, axis: [f64; 2], p: &Params, need: f32) -> bool {
    let mm = f.shape.res.mm();
    let ground = f.shape.level as f64 * mm;
    let half = (p.entrance_w / 2.0 / mm).ceil() as i32 + 1;
    let layers = (p.found_depth / mm) as i32;
    (0..layers).all(|k| {
        let z = ground - (k as f64 + 0.5) * mm;
        (-half..=half).any(|i| (-half..=half).any(|j| f.at([(axis[0] + i as f64 * mm) as f32, (axis[1] + j as f64 * mm) as f32, z as f32]).0 >= need))
    })
}

/// Pieces of a nest, in mm: x and y from the entrance, z the depth below the ground.
pub enum Shape {
    /// Two ends and a radius.
    Tunnel(P, P, f64),
    /// Centre, half axes, and the angle it is turned about the vertical.
    Chamber(P, P, f64),
}
impl Shape {
    /// Distance to the wall, positive inside. Exact for a tunnel, first order for a chamber.
    pub fn air(&self, p: P) -> f64 {
        match *self {
            Shape::Tunnel(a, b, r) => {
                let (pa, ba) = (sub(p, a), sub(b, a));
                let d = madd(pa, ba, -(dot(pa, ba) / dot(ba, ba)).clamp(0.0, 1.0));
                r - dot(d, d).sqrt()
            }
            Shape::Chamber(c, s, turn) => {
                let q = sub(p, c);
                let (sn, cs) = libm::sincos(turn);
                let q = [q[0] * cs + q[1] * sn, q[1] * cs - q[0] * sn, q[2]];
                let square = |x: f64| x * x;
                let k0 = (0..3).map(|i| square(q[i] / s[i])).sum::<f64>().sqrt();
                let k1 = (0..3).map(|i| square(q[i] / (s[i] * s[i]))).sum::<f64>().sqrt();
                if k1 < 1e-9 { s[2] } else { k0 * (1.0 - k0) / k1 }
            }
        }
    }
    pub fn bounds(&self) -> (P, P) {
        match *self {
            Shape::Tunnel(a, b, r) => ([0, 1, 2].map(|i| a[i].min(b[i]) - r), [0, 1, 2].map(|i| a[i].max(b[i]) + r)),
            Shape::Chamber(c, s, _) => {
                let m = s[0].max(s[1]);
                (sub(c, [m, m, s[2]]), madd(c, [m, m, s[2]], 1.0))
            }
        }
    }
}

/// Chambers thinning out with depth, three shafts, and tunnels that join every chamber to the
/// rest. An estimate generator, not a claim about real nests. 5,000 workers get the study's 99
/// chambers and 20 m of tunnel; fewer get fewer of the same size, closer to the surface.
pub struct Nest {
    pub shapes: Vec<Shape>,
    /// Centre and half axes, shallowest first.
    pub chambers: Vec<(P, P)>,
    /// Points on the tunnels' middle lines, for placing ants.
    pub points: Vec<P>,
    pub tunnel_mm: f64,
}

struct Rng(u64, u64);
impl Rng {
    fn u(&mut self) -> f64 { self.1 += 1; (spread(self.0, self.1) >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
}

impl Nest {
    pub fn new(workers: usize, seed: u64) -> Nest {
        const TURN: f64 = std::f64::consts::TAU;
        let g = &mut Rng(seed, 0);
        let share = workers as f64 / 5000.0;
        let near = libm::cbrt(share); // a smaller nest is a shallower, narrower one
        let mut n = Nest { shapes: vec![], chambers: vec![], points: vec![[0.0; 3]], tunnel_mm: 0.0 };
        for _ in 0..((99.0 * share).round() as usize).max(1) {
            let depth = loop {
                let d = -90.0 * near * libm::log(1.0 - g.u());
                if d < 300.0 * near { break d; }
            };
            let (r, t) = (120.0 * near * g.u().sqrt(), g.r(0.0, TURN));
            let c = [r * libm::cos(t), r * libm::sin(t), depth + 4.0];
            let s = [g.r(15.0, 25.0), g.r(5.0, 10.0), g.r(2.2, 3.8)];
            n.shapes.push(Shape::Chamber(c, s, g.r(0.0, TURN / 2.0)));
            n.chambers.push((c, s));
        }
        n.chambers.sort_by(|a, b| a.0[2].total_cmp(&b.0[2]));
        for k in 0..3 {
            let k = k as f64;
            n.dig([0.0; 3], [20.0 * (k - 1.0), 10.0 * k, (550.0 + 70.0 * k) * near], g);
        }
        for i in 0..n.chambers.len() {
            let c = n.chambers[i].0;
            let far = |p: &P| { let d = sub(*p, c); dot(d, d) };
            let from = *n.points.iter().min_by(|p, q| far(p).total_cmp(&far(q))).unwrap();
            n.dig(from, c, g);
        }
        while n.tunnel_mm < 20_000.0 * share {
            let b = n.points[(g.u() * n.points.len() as f64) as usize];
            let (t, l) = (g.r(0.0, TURN), g.r(20.0, 60.0));
            n.dig(b, [(b[0] + l * libm::cos(t)).clamp(-216.0, 214.0), (b[1] + l * libm::sin(t)).clamp(-216.0, 214.0), (b[2] + g.r(-20.0, 30.0)).clamp(0.0, 660.0)], g);
        }
        n
    }
    /// A tunnel in pieces of about 3 mm, each bent and widened a little at random.
    fn dig(&mut self, a: P, b: P, g: &mut Rng) {
        let d = sub(b, a);
        let l = dot(d, d).sqrt();
        let m = (l / 3.0).ceil().max(1.0) as usize;
        let mut p = a;
        for i in 1..=m {
            let mut q = madd(a, d, i as f64 / m as f64);
            if i < m { q = madd(q, [g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0)], 1.0); }
            self.shapes.push(Shape::Tunnel(p, q, g.r(0.95, 1.85)));
            self.points.push(q);
            p = q;
        }
        self.tunnel_mm += l;
    }
    /// Opens it in a world, the entrance at the arena's centre, holes rounded up. Nothing above
    /// the ground is touched.
    pub fn build(&self, s: &mut Store) {
        let mm = s.shape.res.mm();
        let c = [s.shape.n[0] as f64 * mm / 2.0, s.shape.n[1] as f64 * mm / 2.0, s.shape.level as f64 * mm];
        for shape in &self.shapes {
            let (lo, hi) = shape.bounds();
            open(s, [c[0] + lo[0] - mm, c[1] + lo[1] - mm, c[2] - hi[2] - mm], [c[0] + hi[0] + mm, c[1] + hi[1] + mm, c[2] - lo[2] + mm],
                 |p| p[2] < c[2] && shape.air([p[0] - c[0], p[1] - c[1], c[2] - p[2]]) > -mm / 2.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::Res;
    #[test]
    fn the_founding_cavity_is_as_wide_as_it_says_and_lets_the_queen_out() {
        for res in Res::ALL { for w in [2.5, 3.0, 3.5, 4.0, 4.5, 5.0] {
            // In a 2.5 mm shaft the queen has no allowance (spec 01 step 6).
            let p = Params { entrance_w: w, queen_gaster_allow: if w < 3.0 { 0.0 } else { 0.25 }, ..Params::default() };
            let mut s = Store::new(crate::store::Shape::new(res, [64, 64], 40, 8, None), 1.0);
            let axis = founding(&mut s, &p);
            let r = s.reached_from_sky();
            assert_eq!(r.below, r.open_below);
            assert_eq!(s.recount(0), Stock::default());
            // T-1-06: across, the circle of the same area; upright, the open voxels on the axis
            // below the shaft's foot and above it.
            let mm = res.mm();
            let level = s.shape.level;
            let across = |z: i32| 2.0 * ((0..s.shape.n[1]).flat_map(|y| (0..s.shape.n[0]).map(move |x| [x, y, z])).filter(|v| !s.is_solid(*v)).count() as f64 * mm * mm / std::f64::consts::PI).sqrt();
            let k = res.per_mm();
            let middle = axis.map(|x| (x / mm) as i32);
            let below = (0..level - 25 * k).filter(|z| !s.is_solid([middle[0], middle[1], *z])).count() as f64 * mm;
            for (built, said) in [(across(level - 1), w), (across(level - 10 * k), w), (across(level - 25 * k), 16.0), (2.0 * below, 6.0)] {
                assert!((built - said).abs() <= mm, "{built} for {said} at {res:?}");
            }
            let f = Field::new(&s, 2.4, 1);
            assert!(founding_passes(&f, axis, &p, crate::walk::Body::queen(&p, res).need), "{w} at {res:?}");
            assert!(!founding_passes(&f, axis, &p, w as f32));
        }}
    }
    #[test]
    fn a_nest_hangs_together() {
        let n = Nest::new(150, 1);
        let mut s = Store::new(crate::store::Shape::standard(Res::Quarter), 1.0);
        n.build(&mut s);
        let r = s.reached_from_sky();
        assert!(r.below as f64 > 0.999 * r.open_below as f64, "{} of {}", r.below, r.open_below);
        assert_eq!(s.recount(0), Stock::default());
    }
}
