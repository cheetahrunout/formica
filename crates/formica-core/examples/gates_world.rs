//! Gates 3.1, 3.1b and 3.4 (docs/FORMICA2-PLAN.md section 7): worlds of 5,000 and 1,300 ants who walk, touch, feel for
//! marks, lay them, look for sky, dig and drop. `cargo run --release -p formica-core --example gates_world`
//! or one part of it: `one` (3.1, 3.1b), `0.5` (of these only 0.5 mm), `threads` (3.4). Nothing else may run on the machine.
use formica_core::{draw::*, edit::Act, params::*, random::*, rest::Rates, senses::Senses, units::*, world::*};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// All who carry nothing dig, at a rate that makes 8 digs a tick among 5,000.
const CEILING: AtRandom = AtRandom { dig: 0.2, drop: 0.2, ..AtRandom::AWAKE };
/// The last 500 of 5,000 stay where they are, on loose spoil, and shift it.
struct Idle;
const IDLE: AtRandom = AtRandom { stop: 1e9, ..AtRandom::AWAKE };
impl Idle { fn of(me: &Ant) -> AtRandom { if me.id < 4500 { AtRandom::AWAKE } else { IDLE } } }
impl Program for Idle {
    fn walks(&self, me: &Ant, s: &Senses, p: &Params, c: &Chance) -> Wish { Idle::of(me).walks(me, s, p, c) }
    fn rates(&self, me: &Ant, p: &Params) -> Rates { Idle::of(me).rates(me, p) }
    fn rate(&self, me: &Ant, s: &Senses, p: &Params, which: usize) -> f64 { Idle::of(me).rate(me, s, p, which) }
    fn happens(&self, me: &Ant, which: usize) -> Wish { Idle::of(me).happens(me, which) }
}
/// 4,500 ants in the nest, and 500 on a bed of loose spoil 2 mm thick and 40 mm wide, on the ground beside it.
fn with_bed(res: Res) -> World {
    let r = |j: u64, k: u64| share(spread(j, k));
    let at = |j: u64, k: u64, wide: f64| [400.0 + wide * (r(j, k) - 0.5), 256.0 + wide * (r(j + 1, k) - 0.5)];
    let mut w = nest_world(res, 4500, 1, 1, Params::default(), |s| for k in 0..12_800 {
        let [x, y] = at(1, k, 40.0);
        if let Ok(p) = s.plan_drop(fine([x, y, 764.0]), k, |_| true) { s.carry_out(&p); }
    });
    let mut k = 0;
    while w.ants().len() < 5000 { let [x, y] = at(3, k, 38.0); w.add([x as f32, y as f32, 763.5]); k += 1; }
    w
}

/// Notes when the last ant of a tick was asked, which is when the first phase ends.
struct Noted<'a, Q> { is: &'a Q, from: Instant, last: AtomicU64 }
impl<Q> Noted<'_, Q> { fn note(&self) { self.last.store(self.from.elapsed().as_nanos() as u64, Relaxed); } }
impl<Q: Program> Program for Noted<'_, Q> {
    fn walks(&self, me: &Ant, s: &Senses, p: &Params, c: &Chance) -> Wish { self.note(); self.is.walks(me, s, p, c) }
    fn rates(&self, me: &Ant, p: &Params) -> Rates { self.is.rates(me, p) }
    fn rate(&self, me: &Ant, s: &Senses, p: &Params, which: usize) -> f64 { self.is.rate(me, s, p, which) }
    fn happens(&self, me: &Ant, which: usize) -> Wish { self.is.happens(me, which) }
}
/// The share of a tick, on one thread, that is spent in the second phase.
fn serial(w: &mut World, is: &impl Program, ticks: u64) -> f64 {
    let q = Noted { is, from: Instant::now(), last: AtomicU64::new(0) };
    let (mut second, mut all, mut before) = (0, 0, q.from.elapsed().as_nanos() as u64);
    w.run(ticks, 1, &q, |_| { let now = q.from.elapsed().as_nanos() as u64; second += now - q.last.load(Relaxed); all += now - before; before = now; });
    second as f64 / all as f64
}
/// Seconds for one tick, over a stretch of `ticks`.
fn tick(w: &mut World, q: &impl Program, threads: usize, ticks: u64) -> f64 {
    let t = Instant::now();
    w.run(ticks, threads, q, |_| {});
    t.elapsed().as_secs_f64() / ticks as f64
}
fn middle(mut x: Vec<f64>) -> f64 { x.sort_by(f64::total_cmp); x[x.len() / 2] }

/// All made at once, and each run on for `ticks`.
fn made<T: Sync>(cases: &[T], f: impl Fn(&T) -> World + Sync) -> Vec<World> {
    std::thread::scope(|s| { let t: Vec<_> = cases.iter().map(|c| { let f = &f; s.spawn(move || f(c)) }).collect(); t.into_iter().map(|t| t.join().unwrap()).collect() })
}

fn one(only: &[Res]) {
    println!("Gates 3.1 and 3.1b, one thread. Million worker-ticks per second: the middle of nine stretches, and the fastest.");
    println!("Pass on the workstation, at 0.5 mm: 1.0 with everyone awake, 1.7 with half at rest.\n");
    const BOTH: [(&str, AtRandom); 2] = [("awake", AtRandom::AWAKE), ("half at rest", AtRandom::HALF)];
    for res in only.iter().copied() {
        let cases: Vec<_> = [5000, 1300].into_iter().flat_map(|n| BOTH.map(|b| (n, b))).collect();
        // Until as many rest as will, the marks lie, and the crowd of the start has spread out.
        let mut worlds = made(&cases, |(n, (_, q))| { let mut w = nest_world(res, *n, 1, 1, Params::default(), |_| {}); w.run(900, 1, q, |_| {}); w });
        let mut t = vec![vec![]; 4];
        let mut rest = [0; 4];
        // In turn, so that a slow minute of the machine hits all of them.
        for _ in 0..9 { for (k, (n, (_, q))) in cases.iter().enumerate() { rest[k] += worlds[k].resting(); t[k].push(tick(&mut worlds[k], q, 1, 100_000 / *n as u64)); } }
        for (k, (n, (name, _))) in cases.iter().enumerate() {
            let speed = |t: f64| *n as f64 / t / 1e6;
            let touching = worlds[k].ants().iter().map(|a| worlds[k].senses(a.id, |_, s| s.touching().len())).sum::<usize>() as f64 / *n as f64;
            let (best, t) = (t[k].iter().copied().fold(f64::MAX, f64::min), middle(t[k].clone()));
            println!("  {n} ants, {res:?}, {name:<12} ({:>2.0}% at rest, {touching:.1} touch each): {:.3} (fastest {:.3}); {:.0} ticks/s; {:.2} us an ant; state {:x}", rest[k] as f64 / 9.0 / *n as f64 * 100.0, speed(t), speed(best), 1.0 / t, t * 1e6 / *n as f64, worlds[k].hash());
        }
    }
}

fn threads() {
    let cores = std::thread::available_parallelism().unwrap().get();
    println!("Gate 3.4. A run of 5,000 ants on more threads, against one (pass: 8 threads at least 4 times as fast). This machine has {cores}.");
    println!("The share of a tick spent in the second phase, which is not divided, gives what 8 could reach at best.\n");
    for res in [Res::Half, Res::Quarter] {
        let mut w = made(&[0, 1, 2], |k| {
            let nest = || nest_world(res, 5000, 1, 1, Params::default(), |_| {});
            match k { 0 => { let mut w = nest(); w.run(600, 1, &AtRandom::AWAKE, |_| {}); w } 1 => { let mut w = nest(); w.run(600, 1, &CEILING, |_| {}); w } _ => { let mut w = with_bed(res); w.run(600, 1, &Idle, |_| {}); w } }
        });
        let [a, b, c] = &mut w[..] else { unreachable!() };
        share_out(res, "average digging", a, &AtRandom::AWAKE);
        share_out(res, "everyone digging", b, &CEILING);
        share_out(res, "average, 500 idle on spoil", c, &Idle);
    }
}
fn share_out(res: Res, name: &str, w: &mut World, q: &impl Program) {
    let ticks = 30;
    let before = (w.seen, w.tick);
    let (mut t, mut s) = ([(); 3].map(|_| vec![]), vec![]);
    for _ in 0..5 {
        for (k, n) in [1, 2, 4].into_iter().enumerate() { t[k].push(tick(w, q, n, ticks)); }
        s.push(serial(w, q, ticks));
    }
    let (t, s) = (t.map(middle), middle(s));
    let per = |f: fn(&Seen) -> u64| (f(&w.seen) - f(&before.0)) as f64 / (w.tick - before.1) as f64;
    println!("  {res:?}, {name:<26}: {:.2} ms on one; 2 threads {:.2}x, 4 threads {:.2}x; second phase {:.1}%, so 8 threads at most {:.1}x\n      a tick has {:.3} digs, {:.3} drops, {:.3} picked up, {:.2} moves of settling",
        t[0] * 1e3, t[0] / t[1], t[0] / t[2], 100.0 * s, 1.0 / (s + (1.0 - s) / 8.0),
        per(|s| s.done[Act::Dig as usize]), per(|s| s.done[Act::Drop as usize]), per(|s| s.done[Act::Lift as usize]), per(|s| s.slides));
}

fn main() {
    let part = std::env::args().nth(1);
    let is = |p: &str| part.as_deref().map_or(true, |x| x == p);
    if is("one") { one(&[Res::Half, Res::Quarter]); }
    if part.as_deref() == Some("0.5") { one(&[Res::Half]); }
    if is("threads") { threads(); }
}
