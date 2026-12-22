//! Gate 2.7 (docs/FORMICA2-PLAN.md section 7): rest as a drawn time against a roll in every
//! tick, and what a sleeping ant costs.
//! `cargo run --release -p formica-core --example gates_rest`
use formica_core::{draw::*, params::*, random::*, rest::*, units::Res, world::*};
use std::time::Instant;
include!("../tests/shared/rests.rs");

fn main() {
    println!("Gate 2.7. 100,000 rests each way, with nestmates coming and going, a larva growing hungry and\nspoil about her that changes with nothing to tell her: chance of\nsamples as different as these from one source (pass: above 0.01 for seed 1; the others show the spread).");
    let jobs: Vec<u64> = (1..=6).collect();
    let done: Vec<_> = std::thread::scope(|s| { let t: Vec<_> = jobs.iter().map(|k| s.spawn(move || rests(100_000, *k))).collect(); t.into_iter().map(|t| t.join().unwrap()).collect() });
    let mean = |x: &[(u64, usize)]| x.iter().map(|x| x.0).sum::<u64>() as f64 / x.len() as f64 * TICK;
    for (k, (a, b)) in jobs.iter().zip(&done) {
        let (t, kind) = compare(a, b);
        println!("  seed {k}: time {t:.3}, kind {kind:.3}; mean rest {:.3} s drawn, {:.3} s rolled", mean(a), mean(b));
    }
    let (_, faster) = rests_of(100_000, 9, 1.04);
    println!("  rates 4% higher, to see that it can fail: time {:.2e}", compare(&done[0].0, &faster).0);

    println!("\nCost of one ant for one tick, 5,000 ants, one thread, 0.5 mm, contact left out (so many in this small world\nwould touch hundreds each; gate 2.4 has contact in a nest):");
    for (name, p) in [("all asleep", AtRandom { stop: 1e9, leave: 0.0, dig: 0.0, drop: 0.0, hold: 0.0, touch: 0.0 }), ("all walking", AtRandom { stop: 0.0, leave: 1.0, dig: 0.0, drop: 0.0, hold: 0.0, touch: 0.0 })] {
        let mut w = small_world(Res::Half, 5000, 1, 4);
        w.params.contact_gap = -10.0;
        w.run(60, 1, &p, |_| {});
        let n = w.ants().len() as u64;
        let ticks = if w.resting() > 0 { 36_000 } else { 200 };
        let t = Instant::now();
        w.run(ticks, 1, &p, |_| {});
        println!("  {name:<12} {:>8.2} ns ({} of {n} at rest)", t.elapsed().as_secs_f64() * 1e9 / (ticks * n) as f64, w.resting());
    }
}
