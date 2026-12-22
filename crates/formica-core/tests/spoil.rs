//! Loose spoil among ants (step 5.6): that they drop and pick up at the rates it says, walking
//! and resting, and that a whole run with all of it keeps its rules.
use formica_core::{edit::Act, field::Field, params::*, random::*, settle::Ground, store::Vox, units::*, world::*};

/// Dug, dropped, picked up and slid all the while.
const BUSY: AtRandom = AtRandom { stop: 0.5, leave: 0.5, dig: 1.0, drop: 0.5, touch: 1.0, ..AtRandom::NOTHING };
fn world(res: Res, ants: u32, seed: u64) -> World { small_world(res, ants, seed, 1) }
/// All cases at once.
fn each<T: Sync>(cases: &[T], f: impl Fn(&T) + Sync) { std::thread::scope(|s| for c in cases { let f = &f; s.spawn(move || f(c)); }); }

/// Spec 17 steps 3 and 5, and spec 19 step 6a. What she touches in every tick gives the chance
/// that she drops or picks up in it; over a run these add up to how often it happens. Those who
/// rest by themselves: nobody tells them when spoil comes or goes beside them.
#[test]
fn drops_and_picks_up_as_often_as_the_rates_say() {
    // What she touches seldom changes, so every fourth tick stands for four.
    const EVERY: u64 = 4;
    each(&Res::ALL.map(|r| [(r, false), (r, true)]).concat(), |(res, rests)| {
        let (res, rests) = (*res, *rests);
        let (mut want, mut got, mut alone, mut laden) = ([0.0; 2], [0u64; 2], 0.0, 0u64);
        for seed in 0..2 {
            let mut w = world(res, 60, seed);
            // Four times as eager as measured, or little of it would happen in so short a run.
            let program = AtRandom { dig: 0.5, touch: 4.0, stop: if rests { 1e9 } else { 0.0 }, leave: 0.0, ..AtRandom::default() };
            let p = w.params;
            let mut add = |w: &World| for a in w.ants() {
                let n = w.senses(a.id, |_, s| s.pellets()) as f64;
                let rate = if a.load { p.drop_rate_base + 4.0 * p.drop_rate_per_pellet * n } else { 4.0 * p.pickup_rate_per_pellet * n };
                want[a.load as usize] += EVERY as f64 * (1.0 - libm::exp(-rate * TICK));
                if a.load { laden += 1; if n == 0.0 { alone += 1.0; } }
            };
            add(&w);
            w.run(6000, 1, &program, |w| if w.tick < 6000 && w.tick % EVERY == 0 { add(w); });
            assert_eq!(w.resting(), if rests { w.ants().len() } else { 0 });
            // Refused is as good as done here: the chance came.
            got[0] += w.seen.done[Act::Lift as usize] + w.seen.not[Act::Lift as usize];
            got[1] += w.seen.done[Act::Drop as usize] + w.seen.not[Act::Drop as usize];
        }
        println!("{res:?}, {}: picked up {} times, {:.0} by the rates; dropped {}, {:.0}; {:.0}% of the time touching nothing", if rests { "at rest" } else { "walking" }, got[0], want[0], got[1], want[1], 100.0 * alone / laden as f64);
        for k in 0..2 { assert!(got[k] > 50 && (got[k] as f64 - want[k]).abs() < 3.5 * want[k].sqrt(), "{res:?} {rests}: {got:?} against {want:?}"); }
    });
}
/// The distance field between ticks is what working it out afresh gives, though what slides with nobody near
/// is left until the end of the tick.
fn the_field_is_exact(w: &World) {
    let fresh = Field::new(&w.store, 1.2, 1);
    let grid = w.store.brick_grid();
    let mut bricks: Vec<Vox> = w.store.changed_bricks().flat_map(|b| (0..27).map(move |k| [b[0] + k % 3 - 1, b[1] + k / 3 % 3 - 1, b[2] + k / 9 - 1])).filter(|b| (0..3).all(|k| b[k] >= 0 && b[k] < grid[k])).collect();
    bricks.sort_unstable();
    bricks.dedup();
    for b in bricks { for k in 0..512 {
        let v = [b[0] * 8 + (k & 7), b[1] * 8 + (k >> 3 & 7), b[2] * 8 + (k >> 6)];
        assert_eq!(w.field.value(v), fresh.value(v), "tick {}: {v:?}", w.tick);
    }}
}
/// T-INV-04 and T-INV-06 after every fifth tick (after every one: `running.rs`), and after every
/// twentieth that nothing that could move is forgotten; with every part of it at work at each resolution and bulk.
#[test]
fn a_run_with_loose_spoil_keeps_its_rules() {
    each(&Res::ALL.map(|r| [(r, 1.0), (r, 1.3)]).concat(), |(res, bulk)| {
        let (res, bulk) = (*res, *bulk);
        let mut w = small_world_with(res, 60, 9, 1, Params { spoil_bulk: bulk, ..Params::default() });
        let mut waited = 0;
        w.run(2500, 1, &BUSY, |w| { waited += w.loose.len(); if w.tick % 5 == 0 { w.check().unwrap(); } if w.tick % 20 == 0 { w.loose.check(w).unwrap(); } if w.tick % 500 == 0 { the_field_is_exact(w); } });
        println!("{res:?} {bulk}: {:?}, {waited} waited", w.seen);
        let s = w.seen;
        assert!(s.done[Act::Lift as usize] > 10 && s.slides > 10 && waited > 0, "{res:?} {bulk}: {s:?}, {waited} waited");
        // They all go, and it comes to rest.
        for id in 0..60 { w.remove(id); }
        w.run(200, 1, &BUSY, |_| {});
        assert!(w.loose.is_empty(), "{} left", w.loose.len());
        // Not `check`: what they carried went with them.
        w.loose.check(&w).unwrap();
        assert_eq!(w.store.stock().sum(), 0);
    });
}
/// Spec 17 step 11: no spoil within half a voxel of an ant's outline, all along it. By points
/// 0.01 mm apart on the lines between her beads.
#[test]
fn spoil_keeps_clear_of_all_of_her() {
    for res in Res::ALL {
        let mut w = world(res, 40, 2);
        w.run(300, 1, &BUSY, |_| {});
        let least = w.params.body_r + res.mm() / 2.0;
        let (mut inside, mut between) = (0, 0);
        for a in w.ants() {
            let beads = [a.pose.head.at, a.pose.middle.at, a.pose.gaster.at].map(|p| p.map(|x| x as f64));
            let far = |p: [f64; 3], q: [f64; 3]| (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>().sqrt();
            let c = beads[1].map(|x| (x / res.mm()).floor() as i32);
            let n = 3 * res.per_mm();
            for k in 0..(2 * n + 1).pow(3) {
                let v = [c[0] + k % (2 * n + 1) - n, c[1] + k / (2 * n + 1) % (2 * n + 1) - n, c[2] + k / (2 * n + 1).pow(2) - n];
                let m = v.map(|x| (x as f64 + 0.5) * res.mm());
                let d = (0..202).map(|i| { let (j, t) = (i / 101, (i % 101) as f64 / 100.0); far(m, [0, 1, 2].map(|x| beads[j][x] + t * (beads[j + 1][x] - beads[j][x]))) }).fold(f64::MAX, f64::min);
                if (d - least).abs() < 2e-3 { continue; }
                let mut who = vec![];
                w.in_way(v, &mut who);
                assert_eq!(who.contains(&a.id), d < least, "{res:?}: {d} from ant {}", a.id);
                if d < least { inside += 1; between += beads.iter().all(|b| far(m, *b) >= least) as u32; }
            }
        }
        println!("{res:?}: {inside} voxels in the way, {between} of them of no bead");
        assert!(inside > 100 && (between > 0 || res == Res::Mm1));
    }
}
