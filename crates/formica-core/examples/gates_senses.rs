//! Gate 2.4 (docs/FORMICA2-PLAN.md section 7): what a walking ant costs in one tick, each part
//! apart, in the nest and the crowd of step 5.0.
//! `cargo run --release -p formica-core --example gates_senses`
//! turn about with the benchmark: `cargo run --release -p formica-bench --bin bench -- --kit`
use formica_core::{draw::*, marks::*, params::*, random::nest_world, rest::Rates, senses::*, units::Res, world::*};
use std::time::Instant;

/// She walks on, and asks for what is named.
#[derive(Clone, Copy, Default)]
struct Ask { contact: bool, antennae: bool, lay: bool, passages: bool, ahead: bool, ground: bool }
impl Program for Ask {
    fn walks(&self, _: &Ant, s: &Senses, p: &Params, c: &Chance) -> Wish {
        let mut turn = p.wander * TICK.sqrt() * normal(c.draw(Stream::Wander, 0));
        if self.contact { turn += 1e-9 * s.touching().len() as f64; }
        if self.antennae { let m = s.antennae(p.sens_d).read(Mark::Home); if m[0] > m[1] && m[0] > m[2] { turn += 0.05; } else if m[2] > m[1] { turn -= 0.05; } }
        if self.passages && s.looks() { turn += 1e-9 * s.passages(p.junction_r).len() as f64; }
        if self.ahead { turn += 1e-9 * s.is_full_ahead(p.ahead_r) as u8 as f64; }
        if self.ground { turn += 1e-9 * s.ground().soil as f64; }
        let mut lay = [0.0; LAID];
        if self.lay { lay[Mark::Home as usize] = 1.0; }
        Wish { turn: turn as f32, walk: (p.speed * TICK) as f32, lay, ..Wish::default() }
    }
    fn rates(&self, _: &Ant, _: &Params) -> Rates { Rates::default() }
    fn happens(&self, _: &Ant, _: usize) -> Wish { Wish::default() }
}

fn world(ants: usize, res: Res, look_every: f64) -> World {
    let mut w = nest_world(res, ants, 1, 4, Params { look_every, ..Params::default() }, |_| {});
    w.run(100, 4, &Ask { lay: true, ..Ask::default() }, |_| {});
    w
}
/// ns for one ant and one tick on one thread.
fn cost(w: &mut World, ask: Ask) -> f64 {
    let n = w.ants().len() as f64;
    let ticks = if ask.ahead { 1 } else { (60_000 / n as u64).max(11) };
    let t = Instant::now();
    w.run(ticks, 1, &ask, |_| {});
    t.elapsed().as_secs_f64() * 1e9 / (ticks as f64 * n)
}

fn main() {
    const NONE: Ask = Ask { contact: false, antennae: false, lay: false, passages: false, ahead: false, ground: false };
    // What she asks for, and whether she looks about her.
    let asks = [("body", NONE, false), ("+contact", Ask { contact: true, ..NONE }, false), ("+antennae", Ask { antennae: true, ..NONE }, false), ("+marking", Ask { lay: true, ..NONE }, false),
        ("+sky", NONE, true), ("all these", Ask { contact: true, antennae: true, lay: true, ..NONE }, true),
        ("+passages", Ask { passages: true, ..NONE }, true), ("+ahead", Ask { ahead: true, ..NONE }, false), ("+ground", Ask { ground: true, ..NONE }, false)];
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
        for _ in 0..if short { 4 } else { 10 } { for (k, (_, ask, look)) in asks.iter().enumerate().take(if short { 6 } else { 9 }) { best[k] = best[k].min(cost(&mut w[*look as usize], *ask)); } }
        print!("{:<28}", format!("{ants} ants, {:?}, {touching:.1} near", res));
        for (k, (name, ..)) in asks.iter().enumerate().take(if short { 6 } else { 9 }) { print!("{:>10.0}", if name.starts_with('+') { best[k] - best[if k == 6 { 4 } else { 0 }] } else { best[k] }); }
        // She looks once every 2 mm at 22 mm/s.
        let looks = Params::default().speed * TICK / 2.0;
        if short { println!(); continue; }
        println!("{:>12.0}{:>12.0}", (best[4] - best[0]) / looks, (best[6] - best[4]) / looks);
    }
}
