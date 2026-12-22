//! Gates 2.1, 2.2, 2.3 and 2.6 (docs/FORMICA2-PLAN.md section 7): can she walk?
//! `cargo run --release -p formica-core --example gates_walk`, about two minutes on four
//! cores; name parts to run only those: accuracy cases queen cover
//! ticks slopes antennae.
#[path = "../tests/fixtures/mod.rs"]
mod fixtures;
use fixtures::*;
use formica_core::{draw::*, field::*, nest, params::*, store::{Shape as World, *}, units::Res, vec::*, walk::*};
use std::f64::consts::PI;

fn main() {
    let asked: Vec<String> = std::env::args().skip(1).collect();
    let parts: [(&str, fn()); 7] = [("accuracy", accuracy), ("cases", cases), ("queen", queen), ("cover", cover), ("ticks", ticks), ("slopes", slopes), ("antennae", antennae)];
    for (name, run) in parts { if asked.is_empty() || asked.iter().any(|a| a == name) { run(); println!(); } }
}

fn quantile(x: &mut [f64], q: f64) -> f64 { x.sort_by(f64::total_cmp); x[((x.len() - 1) as f64 * q) as usize] }
fn unit3(a: Q) -> Q { let l = dot3(a, a).sqrt(); a.map(|x| x / l) }

/// Gates 2.1 and 2.5: the distance and the up she reads, against the shape that was dug. The
/// first two shapes and heights are the voxel study's (section 4.2), on which the gate rests;
/// 0.47 mm is where a worker stands. "Coarse" has one value for each 0.5 mm, made from 0.25 mm voxels.
fn accuracy() {
    println!("Gates 2.1 and 2.5. Error of distance and of her up, holes as declared, 24 placements. Pass at 0.25 mm:\n95th percentile under 0.09 mm and under 15 degrees. \"Less bias\": the same after taking off the mean error.");
    let names = ["tunnel, 2.5 mm (study)", "ball, 6 mm (study)", "slab: glass, soil tilted", "tunnel, 1.7 mm", "tunnel, 3 mm"];
    let heights = [0.2, 0.35, 0.47];
    println!("{:<26}{:>7}{:>8}{:>10}{:>10}{:>11}{:>11}{:>8}", "", "mm", "height", "bias", "95%", "less bias", "degrees", "95%");
    let jobs: Vec<(usize, Res, u64)> = (0..names.len()).flat_map(|k| [Res::Quarter, Res::Half].into_iter().flat_map(move |h| (0..24).map(move |s| (k, h, s)))).collect();
    let done = side_by_side(&jobs, |(k, res, place)| {
        let r = [1.25, 3.0, 0.0, 0.85, 1.5][k];
        // Every placement has a direction of its own; glass stands upright as it does in the world.
        let g = |n| normal(spread(place + 5, n));
        let a = if k == 2 { let t = 0.7 * g(1); [t.cos(), 0.0, t.sin()] } else { unit3([g(1), g(2), g(3)]) };
        let b = if k == 2 { [0.0, 1.0, 0.0] } else { unit3(if a[2].abs() < 0.9 { [-a[1], a[0], 0.0] } else { [0.0, -a[2], a[1]] }) };
        let c = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let shape = |p: Q| -> (f64, Q) { match k {
            1 => { let l = dot3(p, p).sqrt(); (r - l, p.map(|x| -x / l)) }
            // Sheets of glass 5 mm apart, a floor and a roof of soil 3 mm apart.
            2 => { let (g, s) = (2.5 - p[1].abs(), 1.5 - p[2].abs()); if g < s { (g, [0.0, -p[1].signum(), 0.0]) } else { (s, [0.0, 0.0, -p[2].signum()]) } }
            _ => { let l = (p[1] * p[1] + p[2] * p[2]).sqrt(); (r - l, [0.0, -p[1] / l, -p[2] / l]) }
        } };
        let m = if k == 2 { [8.0, 2.5, 8.0] } else { [7.5; 3] };
        let fix = dug_at(res, place, k == 2, m.map(|x| -x), m, |p| { let l = [dot3(p, a), dot3(p, b), dot3(p, c)]; l[0].abs() < 6.0 && shape(l).0 > 0.0 });
        let coarse = Coarse::of(&fix.s, &fix.f);
        let mut out = vec![];
        for i in 0..400_000 {
            let u = |j: u64| 2.0 * share(spread(place * 31 + 7 + j, i)) - 1.0;
            let l = [u(0) * if k == 1 { 3.0 } else { 5.0 }, u(1) * 3.0, u(2) * 3.0];
            let (d, n) = shape(l);
            let Some(h) = heights.iter().position(|h| (d - h).abs() < 0.01) else { continue };
            // Where two walls meet there is no one way up.
            if k == 2 && ((2.5 - l[1].abs()) - (1.5 - l[2].abs())).abs() < 0.6 { continue; }
            let out_of = |l: Q| [0, 1, 2].map(|j| l[0] * a[j] + l[1] * b[j] + l[2] * c[j]);
            let (p, up) = (fix.put(out_of(l)), out_of(n));
            let mut note = |kind: usize, (e, g): (f32, P)| out.push((kind, h, e as f64 - d, dot3(g.map(|x| x as f64), up).clamp(-1.0, 1.0).acos().to_degrees()));
            note(0, fix.f.foot(p));
            if let Some(coarse) = &coarse { note(1, coarse.foot(p)); }
        }
        out
    });
    for (k, name) in names.iter().enumerate() { for (res, kind) in [(Res::Quarter, 0), (Res::Quarter, 1), (Res::Half, 0)] { for (h, height) in heights.iter().enumerate() {
        let x: Vec<(f64, f64)> = jobs.iter().zip(&done).filter(|(j, _)| j.0 == k && j.1 == res).flat_map(|(_, d)| d.iter().filter(|x| x.0 == kind && x.1 == h).map(|x| (x.2, x.3))).collect();
        let bias = x.iter().map(|x| x.0).sum::<f64>() / x.len() as f64;
        let of = |f: &dyn Fn(&(f64, f64)) -> f64| quantile(&mut x.iter().map(f).collect::<Vec<_>>(), 0.95);
        println!("{name:<26}{:>7}{height:>8}{bias:>+10.3}{:>10.3}{:>11.3}{:>11.1}{:>8.1}", if kind == 1 { "coarse".into() } else { res.mm().to_string() },
            of(&|x| x.0.abs()), of(&|x| (x.0 - bias).abs()), x.iter().map(|x| x.1).sum::<f64>() / x.len() as f64, of(&|x| x.1));
    }}}
}

/// Gate 2.5: a value for each 2 x 2 x 2 voxels, their mean, read in between as the fine one is.
struct Coarse { n: [usize; 3], d: Vec<f32> }
impl Coarse {
    fn of(s: &Store, f: &Field) -> Option<Coarse> {
        if s.shape.res != Res::Quarter { return None; }
        let n = s.shape.n.map(|x| x as usize / 2);
        let mut d = Vec::with_capacity(n[0] * n[1] * n[2]);
        // The corner that eight voxels share is where the fine field gives their mean.
        for z in 0..n[2] { for y in 0..n[1] { for x in 0..n[0] { d.push(f.at([x, y, z].map(|c| c as f32 * 0.5 + 0.25)).0); } } }
        Some(Coarse { n, d })
    }
    fn at(&self, p: P) -> (f32, P) {
        let q = p.map(|x| x * 2.0 - 0.5);
        let i = q.map(|x| x as usize);
        let f = [0, 1, 2].map(|k| q[k] - i[k] as f32);
        let (mut d, mut g) = (0.0, [0.0; 3]);
        for k in 0..8 {
            let b = [k & 1, k >> 1 & 1, k >> 2];
            let v = self.d[((i[2] + b[2]) * self.n[1] + i[1] + b[1]) * self.n[0] + i[0] + b[0]];
            let w = [0, 1, 2].map(|j| if b[j] == 1 { f[j] } else { 1.0 - f[j] });
            d += w[0] * w[1] * w[2] * v;
            for j in 0..3 { g[j] += (b[j] as f32 * 2.0 - 1.0) * w[(j + 1) % 3] * w[(j + 2) % 3] * v; }
        }
        (d, g)
    }
    fn foot(&self, p: P) -> (f32, P) {
        let (d, g) = self.at(p);
        let n = unit(g);
        let t1 = unit(cross(n, if n[0].abs() < 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
        let t2 = cross(n, t1);
        (d, unit([(t1, 0.3), (t1, -0.3), (t2, 0.3), (t2, -0.3)].into_iter().fold(n, |s, (t, x)| add(s, unit(self.at(madd(p, t, x)).1)))))
    }
}

/// T-1-01: time spent on each patch of a closed cavity against its area. The area is that of
/// the surface her middle bead moves on, 0.47 mm inside the wall.
fn cover() {
    println!("T-1-01. A closed cavity, holes as declared: patches whose occupancy per area is within 5% of the mean\n(pass: 95%), the worst patch, and the fewest independent visits to one patch (pass: 4,000).");
    const ANTS: u32 = 480;
    let p = Params::default();
    let half = [7.0, 5.0, 3.0]; // the box
    let inner = half.map(|h| h - p.body_r);
    let cells = |k: usize| ((2.0 * inner[k] / 2.6).round() as usize).max(1);
    // Patches of a sphere: 8 bands of equal height by 8 sectors, all of one area.
    let ball = |q: Q| { let r = dot3(q, q).sqrt(); let z = ((q[2] / r + 1.0) * 4.0) as usize; let a = ((q[1].atan2(q[0]) / PI + 1.0) * 4.0) as usize; z.min(7) * 8 + a.min(7) };
    let faces: Vec<(usize, usize, usize, usize, usize)> = (0..6).scan(0, |at, f| { let (u, v) = ((f / 2 + 1) % 3, (f / 2 + 2) % 3); let from = *at; *at += cells(u) * cells(v); Some((f, u, v, from, *at)) }).collect();
    let cube = |q: Q| {
        let f = (0..6).min_by(|a, b| { let d = |f: usize| inner[f / 2] - q[f / 2] * if f & 1 == 1 { 1.0 } else { -1.0 }; d(*a).total_cmp(&d(*b)) }).unwrap();
        let (_, u, v, from, _) = faces[f];
        let cell = |k: usize| (((q[k] / inner[k] + 1.0) / 2.0 * cells(k) as f64).max(0.0) as usize).min(cells(k) - 1);
        from + cell(u) * cells(v) + cell(v)
    };
    let cube_area: Vec<f64> = faces.iter().flat_map(|&(_, u, v, a, b)| vec![4.0 * inner[u] * inner[v] / (cells(u) * cells(v)) as f64; b - a]).collect();
    for (name, ball_shaped, area) in [("ball, 10 mm across", true, vec![1.0; 64]), ("box, 14 x 10 x 6 mm", false, cube_area)] { for res in Res::ALL.into_iter().rev() {
        let jobs: Vec<u32> = (0..ANTS).collect();
        // Every ant has a placement of the grid shared with 39 others. The box lies on the faces
        // of voxels: shifted, its walls are built up to half a voxel from where its patches are
        // drawn, and at 1 mm that alone puts 19 of 62 patches outside the band.
        let fixes: Vec<Fix> = (0..12).map(|place| dug(res, if ball_shaped { place } else { FACES }, false, BAND, [-8.0; 3], [8.0; 3], |q| if ball_shaped { dot3(q, q) < 25.0 } else { (0..3).all(|k| q[k].abs() < half[k]) })).collect();
        let b = Body::worker(&p, res);
        let runs = side_by_side(&jobs, |who| {
            let fix = &fixes[who as usize % fixes.len()];
            let mut n = vec![0u32; area.len()];
            let mut a = Ant::put(&fix.f, &b, fix.put([0.3, 0.2, -2.0]), None, 11, who).expect("fits");
            for k in 0..33_000 {
                a.tick(&fix.f, &b, &p, 11, DT, |_| 1.0);
                if k >= 3000 { let q = fix.from(a.pose.middle.at); n[if ball_shaped { ball(q) } else { cube(q) }] += 1; }
            }
            (n, a.blocked as f64 / a.ticks as f64)
        });
        let whole: f64 = area.iter().sum();
        let (mut near, mut worst, mut visits) = (0, 0.0f64, f64::MAX);
        for (k, a) in area.iter().enumerate() {
            let x: Vec<f64> = runs.iter().map(|r| r.0[k] as f64 / 30_000.0).collect();
            let mean = x.iter().sum::<f64>() / x.len() as f64;
            let var = x.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / (x.len() - 1) as f64 / x.len() as f64;
            let off = mean / (a / whole) - 1.0;
            near += (off.abs() <= 0.05) as usize;
            if off.abs() > worst.abs() { worst = off; }
            visits = visits.min(mean * (1.0 - mean) / var * mean);
        }
        println!("  {name:<22}{:>5} mm: {near:>3} of {} patches, worst {:+.1}%, visits {:.0}, blocked {:.2}%", res.mm(), area.len(), 100.0 * worst, visits, 100.0 * runs.iter().map(|r| r.1).sum::<f64>() / ANTS as f64);
    }}
}

/// T-1-02: the same walk on flat ground in ticks of half and twice the length.
fn ticks() {
    println!("T-1-02. Speed and turning on flat ground by length of tick (pass: within 5% of the default's).");
    let p = Params::default();
    for res in [Res::Half, Res::Quarter] {
        let s = Store::new(World::new(res, [2560, 2560], 40, 16, None), 1.0);
        let f = Field::new(&s, BAND, 1);
        let b = Body::worker(&p, res);
        let jobs: Vec<(usize, u32)> = (0..3).flat_map(|k| (0..200).map(move |w| (k, w))).collect();
        let runs = side_by_side(&jobs, |(k, who)| {
            let per_second = [60u64, 120, 30][k];
            let mut a = Ant::put(&f, &b, [1280.0, 1280.0, 40.5], None, 3 + k as u64, who).unwrap();
            let (mut path, mut radii) = (0.0, vec![]);
            for _ in 0..50 {
                let way = a.pose.middle.way;
                for _ in 0..per_second { let was = a.pose.middle.at; a.tick(&f, &b, &p, 3 + k as u64, 1.0 / per_second as f64, |_| 1.0); let d = sub(a.pose.middle.at, was); path += dot(d, d).sqrt() as f64; }
                // The angle she turned through in a second, and the circle it belongs to.
                radii.push(22.0 / (dot(cross(way, a.pose.middle.way), [0.0, 0.0, 1.0]).atan2(dot(way, a.pose.middle.way)) as f64).abs().max(1e-6));
            }
            (path / 50.0, radii)
        });
        let of: Vec<(f64, f64)> = (0..3).map(|k| {
            let mine: Vec<_> = jobs.iter().zip(&runs).filter(|(j, _)| j.0 == k).map(|x| x.1).collect();
            (mine.iter().map(|r| r.0).sum::<f64>() / mine.len() as f64, quantile(&mut mine.iter().flat_map(|r| r.1.iter().copied()).collect::<Vec<_>>(), 0.5))
        }).collect();
        for (k, name) in ["1/60 s", "1/120 s", "1/30 s"].iter().enumerate() { println!("  {:>4} mm, {name:<8} {:.3} mm/s ({:.3}), median turning radius {:.1} mm ({:.3})", res.mm(), of[k].0, of[k].0 / of[0].0, of[k].1, of[k].1 / of[0].1); }
    }
}

/// T-1-04 and T-1-05: up and down an open slope.
fn slopes() {
    println!("T-1-04, T-1-05. An open slope at 0.5 mm, 100 ants a tilt: speed up over speed down (pass 0.9 to 1.11), and\nspeed over that on the flat (pass at 60 degrees: 0.25 to 0.45).");
    let p = Params::default();
    let res = Res::Half;
    for tilt in [0.0f64, 15.0, 30.0, 45.0, 60.0, 75.0] {
        let t = tilt.to_radians();
        // Rising along x through the middle of a block 96 mm wide.
        let height = move |x: f64| 48.0 + ((x - 48.0) * t.tan()).clamp(-40.0, 40.0);
        let jobs: Vec<u32> = (0..100).collect();
        let runs = side_by_side(&jobs, |who| {
            let mut s = Store::new(World::new(res, [96, 64], 96, 16, None), 1.0);
            let shift = share(spread(9, who as u64)) - 0.5;
            nest::open(&mut s, [0.0, 0.0, 0.0], [96.0, 64.0, 96.0], |q| q[2] > height(q[0] + shift));
            let f = Field::new(&s, BAND, 1);
            let b = Body::worker(&p, res);
            let mut path = [0.0; 2];
            let mut time = [0.0; 2];
            for again in 0..20u64 {
                let start = [48.0 - 0.5 * t.sin() as f32, 32.0, 48.0 + 0.5 * t.cos() as f32];
                let Some(mut a) = Ant::put(&f, &b, start, None, again, who) else { continue };
                for _ in 0..240 {
                    let was = a.pose.middle;
                    a.tick(&f, &b, &p, again, DT, |s| slope_factor(s.up, &p));
                    let d = sub(a.pose.middle.at, was.at);
                    // The sides of the world would turn her.
                    let at = a.pose.middle.at;
                    if (at[2] - 48.0).abs() > 30.0 || (at[0] - 48.0).abs() > 40.0 || (at[1] - 32.0).abs() > 24.0 { break; }
                    // Within 30 degrees of straight up or straight down (on the flat: of x).
                    let along = was.way[0] as f64 * t.cos() + was.way[2] as f64 * t.sin();
                    if along.abs() > 0.866 { let k = (along < 0.0) as usize; path[k] += dot(d, d).sqrt() as f64; time[k] += DT; }
                }
            }
            (path, time)
        });
        let speed = |k: usize| runs.iter().map(|r| r.0[k]).sum::<f64>() / runs.iter().map(|r| r.1[k]).sum::<f64>();
        println!("  {tilt:>2} degrees: up {:.2} mm/s, down {:.2}, ratio {:.3}, of flat {:.3}", speed(0), speed(1), speed(0) / speed(1), (speed(0) + speed(1)) / 2.0 / p.speed);
    }
}

/// Gate 2.3: do antennae read the gallery next door?
fn antennae() {
    println!("Gate 2.3. Two parallel 1.7 mm tunnels: of 24,000 places her antennae reached from one, how many lie\nin the other (pass: none through 1 mm).");
    let p = Params::default();
    for res in [Res::Quarter, Res::Half] { for wall in [1.0, 0.5] {
        let c = 1.7 + wall;
        let jobs: Vec<u64> = (0..20).collect();
        let bad: usize = side_by_side(&jobs, |place| {
            let fix = dug(res, place, false, BAND, [-12.0, -2.0, -2.0], [12.0, c + 2.0, 2.0], |q| q[0].abs() < 12.0 && (q[1] * q[1] + q[2] * q[2] <= 0.7225 || (q[1] - c).powi(2) + q[2] * q[2] <= 0.7225));
            let b = Body::worker(&p, res);
            (0..400).map(|who| -> usize {
                let Some(a) = Ant::put(&fix.f, &b, fix.put([2.0 * share(spread(place, who)) - 1.0, 0.1, -0.2]), None, place, who as u32) else { return 0 };
                fix.f.antennae(&b, &a.pose, p.sens_d as f32, p.sens_a as f32).iter().filter(|e| fix.from(e.at)[1] > c / 2.0).count()
            }).sum::<usize>()
        }).into_iter().sum();
        println!("  {:>4} mm, wall {wall} mm: {bad}", res.mm());
    }}
}

/// T-1-03, gate 2.6 and the rest of the review's movement tests.
fn cases() {
    let c = |case, up, rough, text| Row { case, up, rough, text };
    use Case::*;
    let rows = [
        c(Bend, false, false, "right-angle bend in a 1.7 mm tunnel"), c(Bend, true, false, "  the same, rounded up"), c(Bend, true, true, "  the same, rounded up, rough"),
        c(DeadEnd, false, false, "turn in a dead end, 10 mm back"), c(DeadEnd, true, false, "  the same, rounded up"), c(DeadEnd, true, true, "  the same, rounded up, rough"),
        c(In(0.5), false, false, "placed in a 0.5 mm tunnel, passes"), c(In(0.7), false, false, "  0.7 mm"), c(In(1.2), false, false, "  1.2 mm"),
        c(In(1.2), true, false, "  1.2 mm, rounded up"), c(In(1.7), true, false, "  1.7 mm, rounded up"), c(In(2.0), false, false, "  2 mm"), c(In(2.0), true, false, "  2 mm, rounded up"),
        c(In(3.0), false, false, "  3 mm"), c(In(3.0), true, false, "  3 mm, rounded up"),
        c(Gap(1.7), false, false, "finds and enters a 1.7 mm tunnel"), c(Chamber, false, false, "founding chamber to the surface"), c(Chamber, true, false, "  the same, rounded up"),
        c(Queen, true, false, "queen (1.25) up the 3 mm shaft"),
    ];
    const PLACES: u64 = 12;
    println!("Share of 480 ants (40 in each of {PLACES} placements of the voxel grid) that reach the goal;\nfewest of 40 in one placement; median time; largest share of blocked ticks for one ant.\n");
    println!("{:<38}{:>28}{:>30}", "", "0.25 mm", "0.5 mm");
    let jobs: Vec<(usize, Res, u64)> = (0..rows.len()).flat_map(|r| [Res::Quarter, Res::Half].into_iter().flat_map(move |h| (0..PLACES).map(move |s| (r, h, s)))).collect();
    let done = side_by_side(&jobs, |(r, h, s)| walkers(rows[r], h, s));
    for (r, row) in rows.iter().enumerate() {
        print!("{:<38}", row.text);
        for h in [Res::Quarter, Res::Half] {
            let d: Vec<_> = jobs.iter().zip(&done).filter(|(j, _)| j.0 == r && j.1 == h).map(|x| x.1).collect();
            let mut t: Vec<f64> = d.iter().flat_map(|x| x.0.iter().flatten().copied()).collect();
            t.sort_by(f64::total_cmp);
            print!("{:>12.1}% {:>3} {:>6.1} s {:>4.1}%", t.len() as f64 / (0.4 * PLACES as f64), d.iter().map(|x| x.0.iter().flatten().count()).min().unwrap(),
                t.get(t.len() / 2).unwrap_or(&f64::NAN), 100.0 * d.iter().map(|x| x.1).fold(0.0, f64::max));
        }
        println!();
    }
    // The founding cavity always lies the same way in the grid: these are the ants of a real run.
    println!("\nIn the founding cavity itself, 40 ants, 100 s:");
    let built = [(Queen, "queen up the shaft"), (Chamber, "worker to the surface")];
    let jobs: Vec<(usize, Res)> = (0..2).flat_map(|k| Res::ALL.map(|h| (k, h))).collect();
    let done = side_by_side(&jobs, |(k, h)| walkers(c(built[k].0, true, false, ""), h, CENTRED));
    for ((k, h), (t, worst)) in jobs.iter().zip(done) {
        let mut out: Vec<f64> = t.iter().flatten().copied().collect();
        out.sort_by(f64::total_cmp);
        println!("  {:<22} {:>4} mm: {:>2}, median {:>5.1} s, blocked at most {:.1}%", built[*k].1, h.mm(), out.len(), out.get(out.len() / 2).unwrap_or(&f64::NAN), 100.0 * worst);
    }
}

/// Spec 01 step 6: every shaft of the sweep lets the queen out.
fn queen() {
    println!("The queen in the founding cavity itself, by width of the shaft: how many of 40 get out in 300 s from the\nchamber, and their median time.");
    let widths = [2.5, 3.0, 3.5, 4.0, 4.5, 5.0];
    let jobs: Vec<(usize, Res)> = Res::ALL.into_iter().flat_map(|h| (0..widths.len()).map(move |w| (w, h))).collect();
    let done = side_by_side(&jobs, |(w, res)| {
        // In a 2.5 mm shaft her gaster has no allowance.
        let p = Params { entrance_w: widths[w], queen_gaster_allow: if w == 0 { 0.0 } else { 0.25 }, ..Params::default() };
        let (fix, b) = (founding(&p, res, QUEEN_BAND), Body::queen(&p, res));
        let mut t: Vec<f64> = (0..40).filter_map(|who| {
            let mut a = Ant::put(&fix.f, &b, fix.put([0.1, 0.2, -26.5]), None, 5, who)?;
            (0..18_000).find(|_| { a.tick(&fix.f, &b, &p, 5, DT, |_| 1.0); fix.from(a.pose.middle.at)[2] > 0.5 }).map(|k| k as f64 * DT)
        }).collect();
        (t.len(), quantile(&mut t, 0.5))
    });
    for res in Res::ALL {
        print!("  {:>4} mm:", res.mm());
        for (j, (n, t)) in jobs.iter().zip(&done) { if j.1 == res { print!("  {} mm {n} ({t:.0} s)", widths[j.0]); } }
        println!();
    }
}
