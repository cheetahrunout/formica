//! Stage 2, item 2.1: can a three-bead ant do what the rigid capsule could not?
//!
//! Builds each fixture from voxels, takes the exact distance field from them, and
//! walks ants whose body is three beads (head, middle, gaster), each held at
//! standing height on the surface. She fits where every bead has a clearance of
//! BODY_R - CLEAR_TOL. A check of the definition in spec 16, not the phase 1 walker.
//! Run: cargo run --release --bin pose
use std::f64::consts::PI;
type V = [f64; 3];
fn add(a: V, b: V, k: f64) -> V { [a[0] + k * b[0], a[1] + k * b[1], a[2] + k * b[2]] }
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn unit(a: V) -> V { let n = dot(a, a).sqrt().max(1e-12); [a[0] / n, a[1] / n, a[2] / n] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn g(&mut self) -> f64 { (-2.0 * (1.0 - self.u()).ln()).sqrt() * (2.0 * PI * self.u()).cos() }
}

struct Field { n: [usize; 3], lo: V, h: f64, d: Vec<f32> }
impl Field {
    /// Exact distance to the near face of the nearest voxel of the other kind.
    fn new(lo: V, hi: V, h: f64, air: &dyn Fn(V) -> bool) -> Field {
        let n = [0, 1, 2].map(|k| ((hi[k] - lo[k]) / h).ceil() as usize);
        let at = |i: usize, j: usize, k: usize| (i * n[1] + j) * n[2] + k;
        let mut m = vec![false; n[0] * n[1] * n[2]];
        for i in 0..n[0] { for j in 0..n[1] { for k in 0..n[2] {
            m[at(i, j, k)] = air([lo[0] + (i as f64 + 0.5) * h, lo[1] + (j as f64 + 0.5) * h, lo[2] + (k as f64 + 0.5) * h]);
        }}}
        let band = (2.0 / h) as i64 + 1;
        let edt = |want: bool| -> Vec<f32> {
            let mut d: Vec<f32> = m.iter().map(|&a| if a == want { 1e9 } else { 0.0 }).collect();
            for ax in 0..3 {
                let s = d.clone();
                let step = [n[1] * n[2], n[2], 1][ax] as i64;
                for i in 0..n[0] { for j in 0..n[1] { for k in 0..n[2] {
                    let (c, p) = (at(i, j, k), [i, j, k][ax] as i64);
                    let mut b = s[c];
                    for q in (-band).max(-p)..=band.min(n[ax] as i64 - 1 - p) {
                        b = b.min(s[(c as i64 + q * step) as usize] + (q * q) as f32);
                    }
                    d[c] = b;
                }}}
            }
            d.iter().map(|&x| (x as f64).sqrt().min(band as f64) as f32 * h as f32 - h as f32 / 2.0).collect()
        };
        let (a, b) = (edt(true), edt(false));
        let d = (0..m.len()).map(|c| if m[c] { a[c] } else { -b[c] }).collect();
        Field { n, lo, h, d }
    }
    fn d(&self, p: V) -> f64 {
        let (mut i, mut f) = ([0usize; 3], [0.0; 3]);
        for k in 0..3 {
            let q = (p[k] - self.lo[k]) / self.h - 0.5;
            i[k] = (q.floor().max(0.0) as usize).min(self.n[k] - 2);
            f[k] = (q - i[k] as f64).clamp(0.0, 1.0);
        }
        let mut s = 0.0;
        for a in 0..2 { for b in 0..2 { for c in 0..2 {
            let w = [1.0 - f[0], f[0]][a] * [1.0 - f[1], f[1]][b] * [1.0 - f[2], f[2]][c];
            s += w * self.d[((i[0] + a) * self.n[1] + i[1] + b) * self.n[2] + i[2] + c] as f64;
        }}}
        s
    }
    fn normal(&self, p: V) -> V {
        let mut g = [0.0; 3];
        for k in 0..3 { let mut e = [0.0; 3]; e[k] = 0.3; g[k] = self.d(add(p, e, 1.0)) - self.d(add(p, e, -1.0)); }
        unit(g)
    }
}

struct Walk<'a> { f: &'a Field, r: f64, tol: f64, arm: f64, rotate: bool }
impl Walk<'_> {
    /// To standing height; where there is less room than that, to the most open place.
    fn stand(&self, mut p: V) -> V {
        let mut d = self.f.d(p);
        for _ in 0..4 {
            if (self.r - d).abs() < 0.01 { break; }
            let u = self.f.normal(p);
            let go = (self.r - d).clamp(-0.3, 0.3);
            for k in [1.0, 0.5, 0.25] {
                let q = add(p, u, k * go);
                let e = self.f.d(q);
                if (self.r - e).abs() < (self.r - d).abs() - 1e-9 { p = q; d = e; break; }
            }
        }
        p
    }
    /// Walk `dist` along the surface. The heading is carried round a curve by the
    /// rotation that takes the old normal to the new one. Projecting it on the new
    /// tangent plane instead loses the part that crosses a groove, so ants end up
    /// running along grooves (`rotate` false shows it).
    fn march(&self, mut p: V, mut a: V, dist: f64) -> (V, V) {
        let m = (dist / 0.5).ceil().max(1.0);
        let mut u = self.f.normal(p);
        a = unit(add(a, u, -dot(a, u)));
        for _ in 0..m as usize {
            p = self.stand(add(p, a, dist / m));
            let v = self.f.normal(p);
            if self.rotate { let s = add(u, v, 1.0); a = add(a, s, -dot(a, v) / (1.0 + dot(u, v)).max(1e-3)); }
            a = unit(add(a, v, -dot(a, v)));
            u = v;
        }
        (p, a)
    }
    fn fits(&self, p: V, a: V) -> bool {
        let need = self.r - self.tol;
        let back = [-a[0], -a[1], -a[2]];
        self.f.d(p) >= need && self.f.d(self.march(p, a, self.arm).0) >= need && self.f.d(self.march(p, back, self.arm).0) >= need
    }
    /// Random walk; the time she first met `goal`, and her share of blocked ticks.
    fn run(&self, p: V, a: V, dt: f64, secs: f64, wander: f64, goal: &dyn Fn(V) -> bool, g: &mut Rng) -> (Option<f64>, f64) {
        let mut p = self.stand(p);
        let mut a = self.march(p, a, 1e-3).1;
        let mut blocked = 0;
        let n = (secs / dt) as usize;
        for k in 0..n {
            let turn = |a: V, u: V, t: f64| add([a[0] * t.cos(), a[1] * t.cos(), a[2] * t.cos()], cross(u, a), t.sin());
            a = turn(a, self.f.normal(p), wander * dt.sqrt() * g.g());
            let (q, b) = self.march(p, a, 22.0 * dt);
            if self.fits(q, b) { p = q; a = b; } else { blocked += 1; a = turn(a, self.f.normal(p), PI * (0.5 + g.u())); }
            if goal(p) { return (Some(k as f64 * dt), blocked as f64 / (k + 1) as f64); }
        }
        (None, blocked as f64 / n as f64)
    }
}

const R: f64 = 0.47;
fn tol(h: f64) -> f64 { if h < 0.3 { 0.10 } else { 0.15 } }
fn chamber(p: V) -> bool {
    p[2] > 0.0 || (p[0] / 8.0).powi(2) + (p[1] / 8.0).powi(2) + ((p[2] + 25.0) / 3.0).powi(2) <= 1.0
        || (p[0] * p[0] + p[1] * p[1] <= 2.25 && p[2] > -25.0)
}
fn walkers(name: &str, h: f64, seed: u64, rotate: bool, wander: f64, up: f64) -> (Vec<Option<f64>>, f64) {
    let mut g = Rng(seed * 7919 + 1);
    let j = |g: &mut Rng, v: V| [v[0] - h * g.u(), v[1] - h * g.u(), v[2] - h * g.u()];
    let w2 = (0.85 + up) * (0.85 + up);
    let f = match name {
        "bend" => Field::new(j(&mut g, [-3., -3., -3.]), [17., 17., 3.], h, &|p| (p[1] * p[1] + p[2] * p[2] <= w2 && p[0] > -1. && p[0] < 14.85 + up)
            || ((p[0] - 14.).powi(2) + p[2] * p[2] <= w2 && p[1] > -0.85 - up && p[1] < 14.)),
        "dead end" => Field::new(j(&mut g, [-3., -3., -3.]), [17., 3., 3.], h, &|p| p[1] * p[1] + p[2] * p[2] <= w2 && p[0] > -1. && p[0] < 14.),
        _ => Field::new(j(&mut g, [-11., -11., -30.]), [11., 11., 4.], h, &chamber),
    };
    let w = Walk { f: &f, r: R, tol: tol(h), arm: (4.0 - 2.0 * R) / 2.0, rotate };
    let (mut out, mut worst) = (vec![], 0.0f64);
    for _ in 0..40 {
        let a = unit([g.g(), g.g(), g.g()]);
        let (t, b) = match name {
            "bend" => w.run([4., 0., 0.], a, 1. / 60., 30., wander, &|p| p[1] > 8., &mut g),
            "dead end" => w.run([12., 0., 0.], [1., 0., 0.], 1. / 60., 30., wander, &|p| p[0] < 2., &mut g),
            _ => w.run([g.u() - 0.5, g.u() - 0.5, -27.], a, 1. / 60., 300., wander, &|p| p[2] > -0.5, &mut g),
        };
        out.push(t);
        worst = worst.max(b);
    }
    (out, worst)
}

fn main() {
    const PL: u64 = 12; // placements of the voxel grid per fixture
    println!("ants reaching the goal, 40 per placement, {} placements of the grid", PL);
    for (name, rotate, wander, goal) in [("bend", true, 0.34, "round a right-angle bend in a 1.7 mm tunnel, 30 s"),
        ("bend up", true, 0.34, "the same, tunnel rounded up by half a voxel"),
        ("dead end", true, 0.34, "turned in a dead end and came 10 mm back, 30 s"),
        ("dead end up", true, 0.34, "the same, tunnel rounded up by half a voxel"),
        ("chamber", true, 0.34, "from the founding chamber floor to the surface, 300 s"),
        ("chamber", false, 0.34, "the same, heading projected and not rotated"),
        ("chamber", true, 0.17, "the same, WANDER halved"), ("chamber", true, 0.68, "the same, WANDER doubled")] {
        for h in [0.25, 0.5] {
            let hs: Vec<_> = (0..PL).map(|s| (s, name)).collect();
            let r: Vec<_> = std::thread::scope(|sc| {
                let t: Vec<_> = (0..4).map(|k| { let hs = &hs; sc.spawn(move || hs.iter().filter(|x| x.0 % 4 == k).map(|x| (x.0, walkers(x.1.trim_end_matches(" up"), h, x.0, rotate, wander, if x.1.ends_with(" up") { h / 2.0 } else { 0.0 }))).collect::<Vec<_>>()) }).collect();
                t.into_iter().flat_map(|x| x.join().unwrap()).collect()
            });
            let mut t: Vec<f64> = r.iter().flat_map(|x| x.1 .0.iter().flatten().copied()).collect();
            t.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mut by: Vec<_> = r.iter().map(|x| (x.0, x.1 .0.iter().flatten().count())).collect();
            by.sort();
            println!("res {:.2}  {:>3}% {}: median {:.1} s, 90th percentile {:.1} s; fewest in one placement {}", h, 100 * t.len() / (40 * PL as usize), goal,
                t.get(t.len() / 2).unwrap_or(&f64::NAN), t.get(t.len() * 9 / 10).unwrap_or(&f64::NAN), by.iter().map(|x| x.1).min().unwrap());
        }
    }
    for h in [0.25, 0.5, 1.0] { for allow in [0.0, 0.25, 0.5] {
        let r = 1.0 + allow; let mut c = [0; 2];
        for (m, up) in [0.0, h / 2.0].into_iter().enumerate() { for s in 0..60 {
            let mut g = Rng(s * 31 + 5);
            let lo = [-4. - h * g.u(), -4. - h * g.u(), -4.];
            let f = Field::new(lo, [4., 4., 8.], h, &|p| p[0] * p[0] + p[1] * p[1] <= (1.5f64 + up).powi(2));
            let best = (0..21 * 21).map(|k| f.d([(k % 21) as f64 * 0.05 - 0.5, (k / 21) as f64 * 0.05 - 0.5, 2.0])).fold(-9.0, f64::max);
            c[m] += (best >= r - if h > 0.6 { 0.25 } else { tol(h) }) as i32;
        }}
        println!("res {:.2}  queen, bead radius {:.2}, in the built 3 mm shaft: fits {}/60 placements as declared, {}/60 with holes rounded up", h, r, c[0], c[1]);
    }}
}
