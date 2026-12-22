//! Gate 2.4 (docs/FORMICA2-PLAN.md section 7): what a walking ant costs in one tick, each part
//! apart, in the nest and the crowd of step 5.0.
//! `cargo run --release -p formica-core --example gates_senses`
//! turn about with the benchmark: `cargo run --release -p formica-bench --bin bench -- --kit`
use formica_core::{draw::*, marks::*, nest::Nest, params::*, rest::Rates, senses::*, store::*, units::Res, world::*};
use std::time::Instant;

/// She walks on, and asks for what is named.
#[derive(Clone, Copy, Default)]
struct Ask { antennae: bool, lay: bool, passages: bool, ahead: bool, ground: bool }
impl Program for Ask {
    fn walks(&self, _: &Ant, s: &Senses, p: &Params, c: &Chance) -> Wish {
        let mut turn = p.wander * TICK.sqrt() * normal(c.draw(Stream::Wander, 0));
        if self.antennae { let m = s.antennae(p.sens_d).read(Mark::Home); if m[0] > m[1] && m[0] > m[2] { turn += 0.05; } else if m[2] > m[1] { turn -= 0.05; } }
        if self.passages && s.looks() { turn += 1e-9 * s.passages(p.junction_r).len() as f64; }
        if self.ahead { turn += 1e-9 * s.is_full_ahead(p.ahead_r) as u8 as f64; }
        if self.ground { turn += 1e-9 * s.ground().soil as f64; }
        let mut lay = [0.0; LAID];
        if self.lay { lay[Mark::Home as usize] = 1.0; }
        Wish { turn: turn as f32, walk: (p.speed * TICK) as f32, lay, ..Wish::default() }
    }
    fn rates(&self, _: &Ant, _: &Senses, _: &Params) -> Rates { Rates::default() }
    fn happens(&self, _: &Ant, _: usize) -> Wish { Wish::default() }
}

/// As the benchmark has it: six in ten in the shallowest chambers, the others anywhere.
fn world(ants: usize, res: Res, look_every: f64) -> World {
    let nest = Nest::new(ants, 1);
    let mut s = Store::new(Shape::new(res, [512, 512], 760, 24, None), 1.0);
    nest.build(&mut s);
    let c = [256.0, 256.0, 760.0];
    let mut w = World::new(s, Params { home_evap: 2820.0, look_every, ..Params::default() }, 1, 4);
    let shallow = (nest.chambers.len() / 10).max(1).max(nest.chambers.len().min(10));
    let mut n = 0;
    let mut u = || { n += 1; share(spread(77, n)) };
    while w.ants().len() < ants {
        let p = if w.ants().len() * 10 < ants * 6 {
            let (c, s) = nest.chambers[(u() * shallow as f64) as usize];
            [c[0] + (u() - 0.5) * s[1], c[1] + (u() - 0.5) * s[1], c[2]]
        } else { nest.points[(u() * nest.points.len() as f64) as usize] };
        w.add([c[0] + p[0], c[1] + p[1], c[2] - p[2]].map(|x| x as f32));
    }
    w.run(100, 4, &Ask { lay: true, ..Ask::default() }, |_| {});
    w
}
/// ns for one ant and one tick on one thread.
fn cost(w: &mut World, ask: Ask, contact: bool) -> f64 {
    w.params.contact_gap = if contact { 1.0 } else { -10.0 };
    let n = w.ants().len() as f64;
    let ticks = if ask.ahead { 1 } else { (60_000 / n as u64).max(11) };
    let t = Instant::now();
    w.run(ticks, 1, &ask, |_| {});
    t.elapsed().as_secs_f64() * 1e9 / (ticks as f64 * n)
}

fn main() {
    const NONE: Ask = Ask { antennae: false, lay: false, passages: false, ahead: false, ground: false };
    // What she asks for, whether contact is on, and whether she looks about her.
    let asks = [("body", NONE, false, false), ("+contact", NONE, true, false), ("+antennae", Ask { antennae: true, ..NONE }, false, false), ("+marking", Ask { lay: true, ..NONE }, false, false),
        ("+sky", NONE, false, true), ("all these", Ask { antennae: true, lay: true, ..NONE }, true, true),
        ("+passages", Ask { passages: true, ..NONE }, false, true), ("+ahead", Ask { ahead: true, ..NONE }, false, false), ("+ground", Ask { ground: true, ..NONE }, false, false)];
    println!("Gate 2.4. ns for one walking ant and one tick, one thread, fastest of ten; + is on top of the body.\n");
    print!("{:<28}", "");
    for (name, ..) in asks { print!("{name:>10}"); }
    println!("{:>12}{:>12}", "one sky", "one count");
    // `--short` is for running it turn about with the benchmark.
    let short = std::env::args().any(|a| a == "--short");
    let worlds = [(5000, Res::Half), (5000, Res::Quarter), (1320, Res::Half), (1320, Res::Quarter), (5000, Res::Mm1)];
    for (ants, res) in worlds.into_iter().take(if short { 4 } else { 5 }) {
        // In one of them nobody ever looks about her.
        let mut w = [1e30, 2.0].map(|every| world(ants, res, every));
        let touching = w[0].ants().iter().map(|a| w[0].senses(a.id, |_, s| s.touching().len())).sum::<usize>() as f64 / ants as f64;
        // All of them in turn, again and again, so that a slow minute of the machine hits all.
        let mut best = [f64::MAX; 9];
        for _ in 0..if short { 4 } else { 10 } { for (k, (_, ask, contact, look)) in asks.iter().enumerate().take(if short { 6 } else { 9 }) { best[k] = best[k].min(cost(&mut w[*look as usize], *ask, *contact)); } }
        print!("{:<28}", format!("{ants} ants, {:?}, {touching:.1} near", res));
        for (k, (name, ..)) in asks.iter().enumerate().take(if short { 6 } else { 9 }) { print!("{:>10.0}", if name.starts_with('+') { best[k] - best[if k == 6 { 4 } else { 0 }] } else { best[k] }); }
        // She looks once every 2 mm at 22 mm/s.
        let looks = Params::default().speed * TICK / 2.0;
        if short { println!(); continue; }
        println!("{:>12.0}{:>12.0}", (best[4] - best[0]) / looks, (best[6] - best[4]) / looks);
    }
}
