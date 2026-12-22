//! Gates 1.2, 1.3a, 1.3b and 1.4 (docs/FORMICA2-PLAN.md section 7), on the synthetic nest of 5,000
//! workers: what it takes to store, one pellet dug and filled, and a full flood fill.
//! `cargo run --release -p formica-core --example gates_store`
use formica_core::{field::*, nest::*, store::Shape as World, store::*, units::*};
use std::time::Instant;

/// Median and highest of repeated timings, in ms.
fn times(n: usize, mut f: impl FnMut()) -> (f64, f64) {
    let mut t: Vec<f64> = (0..n).map(|_| { let a = Instant::now(); f(); a.elapsed().as_secs_f64() * 1e3 }).collect();
    t.sort_by(f64::total_cmp);
    (t[n / 2], t[n - 1])
}

fn main() {
    let nest = Nest::new(5000, 1);
    println!("nest: {} chambers, {:.1} m of tunnel", nest.chambers.len(), nest.tunnel_mm / 1000.0);
    for res in Res::ALL {
        let mut s = Store::new(World::standard(res), 1.0);
        let t = Instant::now();
        nest.build(&mut s);
        let built = t.elapsed().as_secs_f64();
        let m = s.memory();
        println!("\n{} mm (built in {built:.1} s)", res.mm());
        println!("  1.2  {:.1} MB: directory {:.1}, {} bricks {:.1}, {} material planes {:.1}, partly full places {:.1}", mb(m.bytes()), mb(m.directory), m.stored, mb(m.bricks), m.with_plane, mb(m.planes), mb(m.parts));

        let mut r = None;
        let (mid, high) = times(9, || r = Some(s.reached_from_sky()));
        let r = r.unwrap();
        println!("  1.4  flood fill: median {mid:.1} ms, highest {high:.1}; {:.1} cm3 open, {} of {} voxels reached", r.below as f64 * res.mm().powi(3) / 1000.0, r.below, r.open_below);

        // One pellet out of the wall beside a tunnel's middle line and pressed back, at points
        // all over the nest: the edit alone (1.3a), and then the distance field made right again (1.3b).
        let t = Instant::now();
        let mut f = Field::new(&s, 1.2, 4);
        println!("  field: built in {:.2} s on 4 threads, {:.1} MB in {} bricks", t.elapsed().as_secs_f64(), mb(f.bytes()), f.stored());
        let mut work = Work::default();
        let (mut dig_all, mut both) = (vec![], vec![]);
        let c = [s.shape.n[0], s.shape.n[1], s.shape.level * 2].map(|n| n as f64 * res.mm() / 2.0);
        let (mut dig, mut fill, mut flips, mut n) = (vec![], vec![], 0, 0u64);
        for (i, p) in nest.points.iter().enumerate().skip(1) {
            let head = fine([c[0] + p[0], c[1] + p[1], c[2] - p[2]]);
            if s.is_solid(res.voxel(head)) { continue; }
            // The nearest wall along x.
            let Some(wall) = (1..40).map(|k| [head[0] + k * FINE / 8, head[1], head[2]]).find(|q| s.is_solid(res.voxel(*q))) else { continue };
            // Her head touches the wall she works on (document 08 step 3).
            let head = [wall[0] - FINE * 3 / 5, wall[1], wall[2]];
            if s.is_solid(res.voxel(head)) { continue; }
            let t = Instant::now();
            let Ok(plan) = s.plan_dig(wall, i as u64) else { continue };
            let done = s.carry_out(&plan);
            dig.push(t.elapsed().as_secs_f64() * 1e6);
            f.update(&s, &done.flips, &mut work);
            let first = t.elapsed().as_secs_f64() * 1e6;
            dig_all.push(first);
            flips += done.flips.len();
            let t = Instant::now();
            if let Ok(plan) = s.plan_fill(wall, head, i as u64, |_| true) {
                let done = s.carry_out(&plan);
                fill.push(t.elapsed().as_secs_f64() * 1e6);
                f.update(&s, &done.flips, &mut work);
                both.push(first + t.elapsed().as_secs_f64() * 1e6);
                flips += done.flips.len();
            }
            n += 1;
        }
        let show = |t: &mut Vec<f64>| { t.sort_by(f64::total_cmp); format!("mean {:.1} us, 99th of 100 {:.1}", t.iter().sum::<f64>() / t.len() as f64, t[t.len() * 99 / 100]) };
        println!("  1.3a {n} pellets, {:.1} voxels changed each: dig {}; {} filled: {}", flips as f64 / n as f64, show(&mut dig), fill.len(), show(&mut fill));
        println!("  1.3b with the field: dig {}; dig and fill together {}", show(&mut dig_all), show(&mut both));
        let (fresh, mut wrong) = (Field::new(&s, 1.2, 4), 0);
        for p in &nest.points { let q = [c[0] + p[0], c[1] + p[1], c[2] - p[2]].map(|x| x as f32); wrong += (f.at(q) != fresh.at(q)) as u32; }
        assert_eq!(wrong, 0, "the patched field differs from a fresh one");
        assert_eq!(s.stock().sum(), 0);
        assert_eq!(s.recount((dig.len() - fill.len()) as u32), s.stock());
    }
}
fn mb(b: usize) -> f64 { b as f64 / 1e6 }
