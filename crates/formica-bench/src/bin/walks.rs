//! `cargo run --release -p formica-bench --bin walks`: how careful must a walk along the
//! surface be? The review's movement fixtures (`docs/review-2026-12-22/evidence/bench/src/bin/pose.rs`),
//! with her own step, the walks to head and gaster, and the walks to the antennae each made
//! in one of these ways:
//!   p  as the prototype: slope over a footprint of 0.3 mm, up to 4 corrections to standing height
//!   f  footprint slope, one correction          g  the same, two corrections
//!   1  slope from the one sample that gives the distance, one correction      2  the same, twice
//!   t  slope from the distance at four corners 0.3 mm off    u  slope averaged at four corners
//! Three letters name an ant: own step, head and gaster, antennae. Give the ones to compare;
//! the default is the prototype and the one adopted.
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

struct Walk<'a> { f: &'a Field, r: f64, tol: f64, arm: f64, step: f64, way: [u8; 3] }
impl Walk<'_> {
    /// To standing height; where there is less room than that, to the place with most.
    /// `whole` false: only the part of the correction across her heading.
    fn stand(&self, mut p: V, a: V, whole: bool) -> V {
        let mut d = self.f.d(p);
        for _ in 0..4 {
            if (self.r - d).abs() < 0.01 { break; }
            let mut u = self.f.normal(p);
            let go = (self.r - d).clamp(-0.3, 0.3);
            if !whole { u = add(u, a, -dot(u, a)); }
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
    fn one(&self, p: V) -> (f64, V) {
        let (mut i, mut f) = ([0usize; 3], [0.0; 3]);
        for k in 0..3 {
            let q = (p[k] - self.f.lo[k]) / self.f.h - 0.5;
            i[k] = (q.floor().max(0.0) as usize).min(self.f.n[k] - 2);
            f[k] = (q - i[k] as f64).clamp(0.0, 1.0);
        }
        let mut s = 0.0; let mut g = [0.0; 3];
        for a in 0..2 { for b in 0..2 { for c in 0..2 {
            let v = self.f.d[((i[0] + a) * self.f.n[1] + i[1] + b) * self.f.n[2] + i[2] + c] as f64;
            let (x, y, z) = ([1.0 - f[0], f[0]][a], [1.0 - f[1], f[1]][b], [1.0 - f[2], f[2]][c]);
            s += x * y * z * v; let sg = |k: usize| k as f64 * 2.0 - 1.0;
            g[0] += sg(a) * y * z * v; g[1] += x * sg(b) * z * v; g[2] += x * y * sg(c) * v;
        }}}
        (s, unit(g))
    }
    fn march(&self, p0: V, a0: V, dist: f64) -> (V, V) {
        let way = self.way[if dist < 1.0 { 0 } else if dist < 4.0 { 1 } else { 2 }];
        if way == b'p' { return self.march_old(p0, a0, dist); }
        let m = (dist / self.step).ceil().max(1.0);
        let (mut p, mut u) = (p0, self.f.normal(p0));
        let mut a = unit(add(a0, u, -dot(a0, u)));
        for _ in 0..m as usize {
            let on = add(p, a, dist / m);
            let foot = way == b'f' || way == b'g';
            const TET: [V; 4] = [[1., 1., 1.], [1., -1., -1.], [-1., 1., -1.], [-1., -1., 1.]];
            let look = |p: V| if way == b't' { // slope from the distance at four corners, 0.3 mm along each axis
                    let mut g = [0.0; 3]; for v in TET { g = add(g, v, self.f.d(add(p, v, 0.3))); } (self.f.d(p), unit(g))
                } else if way == b'u' { // the slope averaged at four corners 0.3 mm away
                    let mut g = [0.0; 3]; for v in TET { g = add(g, self.one(add(p, v, 0.3 / 3f64.sqrt())).1, 1.0); } (self.f.d(p), unit(g))
                } else if foot { (self.f.d(p), self.f.normal(p)) } else { self.one(p) };
            let go = |on: V, whole: bool| { let (mut q, mut n) = (on, [0.0; 3]);
                for _ in 0..if way == b'2' || way == b'g' { 2 } else { 1 } {
                    let (d, u) = look(q); n = u;
                    let u = if whole { u } else { add(u, a, -dot(u, a)) };
                    q = add(q, u, (self.r - d).clamp(-0.3, 0.3));
                }
                (q, n) };
            let (mut q, mut n) = go(on, true);
            let gone = add(q, p, -1.0);
            if dot(gone, gone).sqrt() < 0.5 * dist / m { (q, n) = go(on, false); }
            let s = add(u, n, 1.0);
            a = add(a, s, -dot(a, n) / (1.0 + dot(u, n)).max(1e-3));
            a = unit(add(a, n, -dot(a, n)));
            p = q; u = n;
        }
        (p, a)
    }
    fn march_old(&self, mut p: V, mut a: V, dist: f64) -> (V, V) {
        let m = (dist / self.step).ceil().max(1.0);
        let mut u = self.f.normal(p);
        a = unit(add(a, u, -dot(a, u)));
        for _ in 0..m as usize {
            let q = self.stand(add(p, a, dist / m), a, true);
            let gone = add(q, p, -1.0);
            p = if dot(gone, gone).sqrt() < 0.5 * dist / m { self.stand(add(p, a, dist / m), a, false) } else { q };
            let v = self.f.normal(p);
            let s = add(u, v, 1.0);
            a = add(a, s, -dot(a, v) / (1.0 + dot(u, v)).max(1e-3));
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
        let mut p = self.stand(p, [0.0; 3], true);
        let mut a = self.march(p, a, 1e-3).1;
        for _ in 0..200 { if self.fits(p, a) { break; } a = self.march(p, unit([g.g(), g.g(), g.g()]), 1e-3).1; }
        if !self.fits(p, a) { return (None, 1.0); } // no heading fits where she was put
        let mut blocked = 0;
        let n = (secs / dt) as usize;
        for k in 0..n {
            let turn = |a: V, u: V, t: f64| add([a[0] * t.cos(), a[1] * t.cos(), a[2] * t.cos()], cross(u, a), t.sin());
            let a0 = a;
            a = turn(a, self.f.normal(p), wander * dt.sqrt() * g.g());
            let (q, b) = self.march(p, a, 22.0 * dt);
            if self.fits(q, b) { p = q; a = b; } else {
                // Turn on the spot, to a heading at which all three beads fit; if the
                // one drawn does not, keep the old pose and draw again next tick.
                blocked += 1;
                let c = turn(a0, self.f.normal(p), PI * (0.5 + g.u()));
                a = if self.fits(p, c) { c } else { a0 };
            }
            debug_assert!(self.fits(p, a));
            if goal(p) { return (Some(k as f64 * dt), blocked as f64 / (k + 1) as f64); }
        }
        (None, blocked as f64 / n as f64)
    }
}

const R: f64 = 0.47;
fn tol(h: f64) -> f64 { if h < 0.3 { 0.10 } else { 0.15 } }
fn chamber(p: V, up: f64) -> bool {
    p[2] > 0.0 || (p[0] / (8.0 + up)).powi(2) + (p[1] / (8.0 + up)).powi(2) + ((p[2] + 25.0) / (3.0 + up)).powi(2) <= 1.0
        || (p[0] * p[0] + p[1] * p[1] <= (1.5 + up) * (1.5 + up) && p[2] > -25.0)
}
/// One row of the table: a fixture, whether its hole is rounded up, whether its wall is rough.
#[derive(Clone, Copy)]
struct Row { fix: &'static str, up: bool, rough: bool, text: &'static str }

fn walkers(c: Row, h: f64, seed: u64, way: [u8; 3]) -> (Vec<Option<f64>>, f64) {
    let mut g = Rng(seed * 7919 + 1);
    let up = if c.up { h / 2.0 } else { 0.0 };
    let j = |g: &mut Rng, v: V| [v[0] - h * g.u(), v[1] - h * g.u(), v[2] - h * g.u()];
    // `rough` moves the wall in or out by up to half a voxel, separately at every voxel.
    let r2 = |p: V, d: f64| {
        let k = p.iter().fold(seed + 1, |k, x| (k ^ x.to_bits()).wrapping_mul(0x9E3779B97F4A7C15).rotate_left(29));
        (d / 2.0 + up + if c.rough { h * (Rng(k).u() - 0.5) } else { 0.0 }).powi(2)
    };
    let inside = c.fix.strip_prefix("in ");
    let gap = c.fix.strip_prefix("gap ").or(inside).map(|x| x.parse::<f64>().unwrap());
    let f = match c.fix {
        "bend" => Field::new(j(&mut g, [-3., -3., -3.]), [17., 17., 3.], h, &|p| (p[1] * p[1] + p[2] * p[2] <= r2(p, 1.7) && p[0] > -1. && p[0] < 14.85 + up)
            || ((p[0] - 14.).powi(2) + p[2] * p[2] <= r2(p, 1.7) && p[1] > -0.85 - up && p[1] < 14.)),
        "dead end" => Field::new(j(&mut g, [-3., -3., -3.]), [17., 3., 3.], h, &|p| p[1] * p[1] + p[2] * p[2] <= r2(p, 1.7) && p[0] > -1. && p[0] < 14.),
        "chamber" | "queen" => Field::new(j(&mut g, [-11., -11., -30.]), [11., 11., 6.], h, &|p| chamber(p, up)),
        _ => Field::new(j(&mut g, [-4., -4., -4.]), [14., 4., 4.], h, &|p| dot(p, p) <= 9.0 || (p[1] * p[1] + p[2] * p[2] <= r2(p, gap.unwrap()) && p[0] > 0. && p[0] < 12.)),
    };
    let (r, len) = if c.fix == "queen" { (1.25, 9.0) } else { (R, 4.0) };
    let w = Walk { f: &f, r, tol: tol(h), arm: len / 2.0 - r, step: 0.5, way };
    let (mut out, mut worst) = (vec![], 0.0f64);
    for _ in 0..40 {
        let a = unit([g.g(), g.g(), g.g()]);
        let mut go = |p: V, a: V, secs: f64, goal: &dyn Fn(V) -> bool| w.run(p, a, 1. / 60., secs, 0.34, goal, &mut g);
        let (t, b) = match c.fix {
            "bend" => go([4., 0., 0.], a, 30., &|p| p[1] > 8.),
            "dead end" => go([12., 0., 0.], [1., 0., 0.], 30., &|p| p[0] < 2.),
            "queen" => go([0.1, 0.2, -26.5], a, 100., &|p| p[2] > 0.5),
            "chamber" => go([0.1, 0.2, -27.], a, 100., &|p| p[2] > -0.5),
            _ if inside.is_some() => go([5., 0., 0.], [1., 0., 0.], 5., &|p| p[0] > 9.),
            _ => go([0.1, 0.2, -2.], a, 30., &|p| p[0] > 6.),
        };
        out.push(t);
        worst = worst.max(b);
    }
    (out, worst)
}

fn main() {
    let ways: Vec<String> = std::env::args().skip(1).collect();
    let ways = if ways.is_empty() { vec!["ppp".to_string(), "f11".to_string()] } else { ways };
    for w in ways { compare(w.as_bytes().try_into().expect("three letters")); }
}

fn compare(way: [u8; 3]) {
    const PL: u64 = 12; // placements of the voxel grid per fixture
    let c = |fix, up, rough, text| Row { fix, up, rough, text };
    let rows = [
        c("bend", false, false, "right-angle bend in a 1.7 mm tunnel"), c("bend", true, true, "  the same, rounded up, rough"),
        c("dead end", false, false, "turn in a dead end, 10 mm back"), c("dead end", true, true, "  the same, rounded up, rough"),
        c("in 0.7", false, false, "placed in a 0.7 mm tunnel, passes"), c("in 1.2", false, false, "  1.2 mm"), c("in 1.2", true, false, "  1.2 mm, rounded up"),
        c("gap 1.7", false, false, "finds and enters a 1.7 mm tunnel"), c("chamber", false, false, "founding chamber to the surface"),
        c("queen", true, false, "queen (1.25) up the 3 mm shaft"),
    ];
    println!("=== her own step {}, head and gaster {}, antennae {}", way[0] as char, way[1] as char, way[2] as char);
    println!("Share of 480 ants (40 in each of {} placements of the voxel grid) that reach the goal;\nfewest of 40 in one placement; median time; largest share of blocked ticks for one ant.\n", PL);
    println!("{:<38}{:>28}{:>30}", "", "res 0.25", "res 0.50");
    let jobs: Vec<(usize, usize, u64)> = (0..rows.len()).flat_map(|r| (0..2).flat_map(move |h| (0..PL).map(move |s| (r, h, s)))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut done: Vec<((usize, usize, u64), (Vec<Option<f64>>, f64))> = std::thread::scope(|sc| {
        let t: Vec<_> = (0..4).map(|_| sc.spawn(|| { let mut o = vec![]; loop {
            let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if k >= jobs.len() { return o; }
            let (r, h, s) = jobs[k];
            o.push((jobs[k], walkers(rows[r], [0.25, 0.5][h], s, way)));
        }})).collect();
        t.into_iter().flat_map(|x| x.join().unwrap()).collect()
    });
    done.sort_by_key(|x| x.0);
    for (r, row) in rows.iter().enumerate() {
        print!("{:<38}", row.text);
        for h in 0..2 {
            let d: Vec<_> = done.iter().filter(|x| x.0 .0 == r && x.0 .1 == h).map(|x| &x.1).collect();
            let mut t: Vec<f64> = d.iter().flat_map(|x| x.0.iter().flatten().copied()).collect();
            t.sort_by(f64::total_cmp);
            print!("{:>12.1}% {:>3} {:>6.1} s {:>4.1}%", t.len() as f64 / (0.4 * PL as f64), d.iter().map(|x| x.0.iter().flatten().count()).min().unwrap(),
                t.get(t.len() / 2).unwrap_or(&f64::NAN), 100.0 * d.iter().map(|x| x.1).fold(0.0, f64::max));
        }
        println!();
    }
    println!("\nAntennae: two parallel 1.7 mm tunnels. Of 24,000 antenna points taken in one (4.5 mm along the\nsurface, straight and 0.62 rad to each side), the share that ends up in the other:");
    for h in [0.25, 0.5] { for wall in [1.0, 0.5] { { let step = 0.5;
        let (mut bad, mut n) = (0, 0);
        for s in 0..20u64 {
            let mut g = Rng(s * 101 + 9);
            let c = 1.7 + wall;
            let lo = [-9. - h * g.u(), -3. - h * g.u(), -3. - h * g.u()];
            let f = Field::new(lo, [9., 6., 3.], h, &|p| p[1] * p[1] + p[2] * p[2] <= 0.7225 || (p[1] - c).powi(2) + p[2] * p[2] <= 0.7225);
            let w = Walk { f: &f, r: R, tol: tol(h), arm: 1.53, step, way };
            for _ in 0..400 {
                let p = w.stand([2. * g.u() - 1., 0.4 * g.u() - 0.2, 0.4 * g.u() - 0.2], [0.; 3], true);
                let a = w.march(p, unit([g.g(), g.g(), g.g()]), 1e-3).1;
                let u = f.normal(p);
                for t in [0.0f64, 0.62, -0.62] {
                    let b = add([a[0] * t.cos(), a[1] * t.cos(), a[2] * t.cos()], cross(u, a), t.sin());
                    let q = w.march(p, b, 4.5).0;
                    n += 1;
                    bad += (q[1] > c / 2.) as i32;
                }
            }
        }
        println!("res {:.2}  wall {:.1} mm, steps of {:.2} mm: {:.2}%", h, wall, step, 100. * bad as f64 / n as f64);
    }}}
}
