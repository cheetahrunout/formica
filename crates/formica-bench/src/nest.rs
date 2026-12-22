//! The voxel study's synthetic nest (docs/VOXEL-ENGINE-STUDY.md 2.2), ported from its
//! description: chambers thinning out with depth, three shafts, and tunnels that join
//! every chamber to the rest. An estimate generator, not a claim about real nests.
//! Scaled to a colony: 5,000 workers get the study's 99 chambers and 20 m of tunnel;
//! fewer get fewer of the same size, closer to the surface.
use crate::real::*;

/// Millimetres. z runs down; the ground is at `GROUND`.
pub const WORLD: [f64; 3] = [512.0, 512.0, 768.0];
pub const GROUND: f64 = 20.0;

pub enum Shape {
    /// Two ends and a radius.
    Tunnel(V<f64>, V<f64>, f64),
    /// Centre, half axes, and the angle it is turned about the vertical.
    Chamber(V<f64>, V<f64>, f64),
}
impl Shape {
    /// Distance to the wall, positive inside. Exact for a tunnel, first order for a chamber.
    pub fn air(&self, p: V<f64>) -> f64 {
        match *self {
            Shape::Tunnel(a, b, r) => {
                let (pa, ba) = (sub(p, a), sub(b, a));
                let d = madd(pa, ba, -(dot(pa, ba) / dot(ba, ba)).clamp(0.0, 1.0));
                r - dot(d, d).sqrt()
            }
            Shape::Chamber(c, s, turn) => {
                let q = sub(p, c);
                let (sn, cs) = turn.sin_cos();
                let q = [q[0] * cs + q[1] * sn, q[1] * cs - q[0] * sn, q[2]];
                let k0 = (0..3).map(|i| (q[i] / s[i]).powi(2)).sum::<f64>().sqrt();
                let k1 = (0..3).map(|i| (q[i] / (s[i] * s[i])).powi(2)).sum::<f64>().sqrt();
                if k1 < 1e-9 { s[2] } else { k0 * (1.0 - k0) / k1 }
            }
        }
    }
    pub fn bounds(&self) -> (V<f64>, V<f64>) {
        match *self {
            Shape::Tunnel(a, b, r) => ([0, 1, 2].map(|i| a[i].min(b[i]) - r), [0, 1, 2].map(|i| a[i].max(b[i]) + r)),
            Shape::Chamber(c, s, _) => {
                let m = s[0].max(s[1]);
                (sub(c, [m, m, s[2]]), add(c, [m, m, s[2]]))
            }
        }
    }
}

pub struct Nest {
    pub shapes: Vec<Shape>,
    /// Centre and half axes, shallowest first.
    pub chambers: Vec<(V<f64>, V<f64>)>,
    /// Points on the tunnels' middle lines, for placing ants.
    pub points: Vec<V<f64>>,
    pub tunnel_mm: f64,
}

impl Nest {
    pub fn new(workers: usize, seed: u64) -> Nest {
        let g = &mut Rng::new(seed);
        let share = workers as f64 / 5000.0;
        let near = share.cbrt(); // a smaller nest is a shallower, narrower one
        let (cx, cy) = (WORLD[0] / 2.0, WORLD[1] / 2.0);
        let mut n = Nest { shapes: vec![], chambers: vec![], points: vec![[cx, cy, GROUND]], tunnel_mm: 0.0 };
        for _ in 0..((99.0 * share).round() as usize).max(1) {
            let depth = loop {
                let d = -90.0 * near * (1.0 - g.u()).ln();
                if d < 300.0 * near { break d; }
            };
            let (r, t) = (120.0 * near * g.u().sqrt(), g.r(0.0, std::f64::consts::TAU));
            let c = [cx + r * t.cos(), cy + r * t.sin(), GROUND + depth + 4.0];
            let s = [g.r(15.0, 25.0), g.r(5.0, 10.0), g.r(2.2, 3.8)];
            n.shapes.push(Shape::Chamber(c, s, g.r(0.0, std::f64::consts::PI)));
            n.chambers.push((c, s));
        }
        n.chambers.sort_by(|a, b| a.0[2].total_cmp(&b.0[2]));
        for k in 0..3 {
            let k = k as f64;
            n.dig([cx, cy, GROUND], [cx + 20.0 * (k - 1.0), cy + 10.0 * k, GROUND + (550.0 + 70.0 * k) * near], g);
        }
        for i in 0..n.chambers.len() {
            let c = n.chambers[i].0;
            let far = |p: &V<f64>| { let d = sub(*p, c); dot(d, d) };
            let from = *n.points.iter().min_by(|p, q| far(p).total_cmp(&far(q))).unwrap();
            n.dig(from, c, g);
        }
        while n.tunnel_mm < 20_000.0 * share {
            let b = n.points[(g.u() * n.points.len() as f64) as usize];
            let (t, l) = (g.r(0.0, std::f64::consts::TAU), g.r(20.0, 60.0));
            let e = [
                (b[0] + l * t.cos()).clamp(40.0, WORLD[0] - 42.0),
                (b[1] + l * t.sin()).clamp(40.0, WORLD[1] - 42.0),
                (b[2] + g.r(-20.0, 30.0)).clamp(GROUND, WORLD[2] - 88.0),
            ];
            n.dig(b, e, g);
        }
        n
    }
    /// A tunnel in pieces of about 3 mm, each bent and widened a little at random.
    fn dig(&mut self, a: V<f64>, b: V<f64>, g: &mut Rng) {
        let d = sub(b, a);
        let l = dot(d, d).sqrt();
        let m = (l / 3.0).ceil().max(1.0) as usize;
        let mut p = a;
        for i in 1..=m {
            let mut q = madd(a, d, i as f64 / m as f64);
            if i < m { q = add(q, [g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0)]); }
            self.shapes.push(Shape::Tunnel(p, q, g.r(0.95, 1.85)));
            self.points.push(q);
            p = q;
        }
        self.tunnel_mm += l;
    }
}
