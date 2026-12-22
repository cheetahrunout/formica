//! Gate 1.5b (docs/FORMICA2-PLAN.md section 7): 100,000 pellets dropped, with settling after each.
//! `cargo run --release -p formica-core --example gates_spoil`, or one part of it by name: `1`, `0.5`,
//! `0.25` (then how many drops, if not 100,000), `heaps` or `cost`. The parts do not depend on each other.
use formica_core::{random::*, world::*};
include!("../tests/shared/heaps.rs");

/// Pellets dug anywhere and dropped anywhere, half of them on six heaps, in a block with a
/// gallery under it, among bodies that come and go. Now and then everything is looked at.
fn shifts(res: Res, bulk: f64, drops: u64) -> String {
    let t = std::time::Instant::now();
    let mut b = Bare::new(res, 48, 16, 24, bulk, Params::default().spoil_repose);
    b.open([8.0, 20.0, 6.0], [40.0, 28.0, 14.0], |q| q[0] > 8.0 && q[0] < 40.0 && (q[1] - 24.0).hypot(q[2] - 10.0) < 3.0);
    b.open([20.0, 20.0, 8.0], [28.0, 28.0, 16.0], |q| (q[0] - 24.0).hypot(q[1] - 24.0) < 2.0);
    let (mut held, mut done, mut refused, mut most, mut looked, mut stood) = (0i64, 0u64, 0u64, 0u64, 0u32, 0u64);
    let mut k = 0u64;
    while done < drops {
        k += 1;
        let r = |j: u64, a: f64, z: f64| a + (z - a) * share(spread(j + 40, k));
        let any = [r(0, 2.0, 46.0), r(1, 2.0, 46.0), r(2, 8.0, 20.0)];
        if held < 500 { held += b.dig(any) as i64; }
        if held > 0 && spread(50, k) % 2 == 0 {
            let heap = (k / 2 % 6) as f64;
            let at = if k % 2 == 0 { [r(0, 2.0, 46.0), r(1, 2.0, 46.0), 38.0] } else { [9.0 + 6.0 * heap + r(3, -0.5, 0.5), 10.0 + 14.0 * (heap % 3.0) + r(4, -0.5, 0.5), 38.0] };
            if b.drop(at) { held -= 1; done += 1; } else { refused += 1; }
        }
        // One of twenty lies somewhere for 400 rounds.
        b.moved = k % 20 == 0;
        if b.moved {
            let who = (k / 20 % 20) as u32;
            b.bodies.retain(|x| x.0 != who);
            let c = [r(5, 6.0, 42.0), r(6, 6.0, 42.0), r(7, 7.5, 24.0)];
            let n = res.per_mm();
            let to = |x: f64, d: i32| (x * n as f64) as i32 + d * 2 * n;
            if !(to(c[0], -1)..to(c[0], 1)).any(|x| (to(c[1], -1)..to(c[1], 1)).any(|y| (to(c[2], -1)..to(c[2], 1)).any(|z| b.s.is_solid([x, y, z]) && is_in(&b.s, c, [x, y, z])))) { b.bodies.push((who, c)); }
        }
        let mut ticks = 0;
        while b.settle() > 0 { ticks += 1; assert!(ticks < 10_000, "it does not stop"); }
        most = most.max(ticks);
        assert_eq!((b.s.stock().sum(), b.s.stock().carried), (0, held * PELLET as i64), "soil is astray");
        if k % 5000 == 0 { b.check().unwrap(); assert_eq!(b.s.recount(held as u32), b.s.stock()); looked += 1; }
        stood += (b.loose.len() > 0) as u64;
    }
    // Everyone goes.
    b.bodies.clear();
    b.moved = true;
    b.rest();
    b.check().unwrap();
    assert_eq!(b.s.recount(held as u32), b.s.stock());
    let left = b.s.recount(held as u32).sum();
    format!("  {res:?} bulk {bulk}: {:.2} moves a drop, at rest within {most} ticks, {} ticks were full, {refused} drops refused;\n    residual {left}, waiting {}, hanging {} at the end; {looked} looks at every voxel; a body held spoil up in {:.1}% of the rounds ({:.0} s)",
        b.moves as f64 / drops as f64, b.full, b.loose.len(), b.hanging(), 100.0 * stood as f64 / k as f64, t.elapsed().as_secs_f64())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let part = |name: &str| args.is_empty() || args[0] == name;
    let drops = args.get(1).map_or(100_000, |n| n.parse().expect("a number of drops"));
    let jobs: Vec<(Res, f64)> = Res::ALL.into_iter().filter(|r| part(&r.mm().to_string())).flat_map(|r| [1.0, 1.3].map(|b| (r, b))).collect();
    if !jobs.is_empty() { shift(&jobs, drops); }
    if part("heaps") { heaps(); }
    if part("cost") { cost(); }
}
fn shift(jobs: &[(Res, f64)], drops: u64) {
    println!("Gate 1.5b. {drops} pellets dropped, each after a dig somewhere, with settling until nothing moves (pass: residual\nexactly 0 all along, settling always stops, nothing hangs once nobody is in its way):");
    std::thread::scope(|s| { let t: Vec<_> = jobs.iter().map(|(r, b)| s.spawn(move || shifts(*r, *b, drops))).collect(); for t in t { println!("{}", t.join().unwrap()); } });
}
fn heaps() {
    println!("Heaps of pellets let go at one spot 30 mm up. The slope of the flank from 15 to 80% of its height; in brackets what the\nreview's script gave (evidence/results/S-settling.txt):");
    for (res, repose, bulk, pellets, was) in [(Res::Quarter, 34.0, 1.0, 250, 34.7), (Res::Quarter, 40.0, 1.0, 250, 39.7), (Res::Quarter, 40.0, 1.3, 250, 39.7), (Res::Quarter, 45.0, 1.0, 250, 45.7),
        (Res::Half, 34.0, 1.0, 900, 37.1), (Res::Half, 40.0, 1.0, 900, 41.7), (Res::Half, 40.0, 1.3, 900, 43.4), (Res::Half, 45.0, 1.0, 900, 46.0),
        (Res::Mm1, 34.0, 1.0, 3500, 37.6), (Res::Mm1, 40.0, 1.0, 3500, 42.4), (Res::Mm1, 40.0, 1.3, 3500, 42.4), (Res::Mm1, 45.0, 1.0, 3500, 45.1)] {
        let h = heap(res, repose, bulk, pellets);
        println!("  {res:?} bulk {bulk}, {pellets} pellets, SPOIL_REPOSE {repose}: {:.1} degrees ({was}), {:.1} mm high, {:.1} moves a pellet", h.slope, h.height, h.moves);
    }
}
fn cost() {
    println!("What it costs, one thread: 500 ants, half of them at rest, on a level floor 40 mm wide, with and without 2 mm of loose spoil on it:");
    for res in [Res::Half, Res::Quarter] { for bed in [false, true] {
        let mut s = Store::new(Shape::new(res, [64, 64], 16, 16, None), 1.0);
        nest::open(&mut s, [12.0, 12.0, 14.0], [52.0, 52.0, 16.0], |q| q[0] > 12.0 && q[0] < 52.0 && q[1] > 12.0 && q[1] < 52.0 && q[2] > 14.0);
        let r = |j: u64, k: u64| share(spread(j, k));
        if bed { for k in 0..12_800 { if let Ok(p) = s.plan_drop(fine([12.0 + 40.0 * r(1, k), 12.0 + 40.0 * r(2, k), 20.0]), k, |_| true) { s.carry_out(&p); } } }
        let mut w = World::new(s, Params { home_evap: 2820.0, ..Params::default() }, 1, 1);
        for k in 0..500 { w.add([(13.0 + 38.0 * r(3, k)) as f32, (13.0 + 38.0 * r(4, k)) as f32, if bed { 17.5 } else { 14.6 }]); }
        let q = AtRandom { dig: 0.0, hold: 0.0, ..AtRandom::default() };
        w.run(1200, 1, &q, |_| {});
        let was = w.seen;
        let mut best = f64::MAX;
        for _ in 0..8 { let t = std::time::Instant::now(); w.run(300, 1, &q, |_| {}); best = best.min(t.elapsed().as_secs_f64()); }
        let per = |f: fn(&Seen) -> u64| (f(&w.seen) - f(&was)) as f64 / 2400.0;
        println!("  {res:?} {}: {:.2} ms a tick; a tick has {:.2} picked up, {:.2} dropped, {:.2} moves of settling ({} ants)", if bed { "spoil" } else { "bare " }, best / 300.0 * 1e3, per(|s| s.done[3]), per(|s| s.done[1]), per(|s| s.slides), w.ants().len());
    }}
}
