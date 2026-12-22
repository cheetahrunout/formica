//! A run as a whole: the tick, rest, ids and the hash (step 5.3).
use formica_core::{draw::*, params::*, random::*, rest::*, store::*, units::Res, world::*};

const BUSY: AtRandom = AtRandom { stop: 0.5, leave: 0.5, dig: 2.0, drop: 2.0, hold: 0.0, touch: 0.0 };

/// All cases at once.
fn each<T: Sync>(cases: &[T], f: impl Fn(&T) + Sync) { std::thread::scope(|s| for c in cases { let f = &f; s.spawn(move || f(c)); }); }

/// T-INV-04 and T-INV-06 after every tick, with a pellet dug or dropped by each ant every
/// half second.
#[test]
fn soil_and_bodies_stay_where_they_may_be() {
    each(&Res::ALL, |res| {
        let res = *res;
        let mut w = small_world(res, 40, 3, 1);
        let n = w.ants().len();
        assert!(n >= 30, "{n} ants at {res:?}");
        w.check().unwrap();
        let mut rested = 0;
        w.run(1800, 1, &BUSY, |w| { w.check().unwrap(); if w.tick % 20 == 0 { w.loose.check(w).unwrap(); } rested += w.resting(); });
        let s = w.seen;
        assert!(s.done[0] > 300 && s.done[1] > 200 && s.disturbed > 10, "{s:?} at {res:?}");
        println!("{res:?}: {s:?}");
        let share = rested as f64 / 1800.0 / n as f64;
        assert!((0.3..0.7).contains(&share), "{share} at rest");
    });
}
/// Nobody is held anywhere for long, along the sides of the world least of all: at 20,000 ticks
/// one ant had stood blocked there for 34 s, and at 200,000 a third of them.
#[test]
fn no_ant_gets_stuck() {
    each(&[Res::Half, Res::Quarter], |res| {
        let mut w = small_world(*res, 60, 11, 1);
        let mut longest = 0;
        w.run(20_000, 1, &AtRandom::default(), |w| longest = longest.max(w.ants().iter().map(|a| a.blocked).max().unwrap()));
        assert!(longest < 300, "blocked for {} s on end at {res:?}", longest / 60);
    });
}
#[test]
fn threads_change_nothing() {
    let run = |threads| {
        let mut w = small_world(Res::Half, 60, 8, threads);
        let mut h = vec![w.hash()];
        w.run(1500, threads, &BUSY, |w| if w.tick % 100 == 0 { h.push(w.hash()); });
        assert!(w.seen.done[0] > 200 && w.seen.done[1] > 100);
        h
    };
    let one = run(1);
    assert!((1..one.len()).all(|k| !one[..k].contains(&one[k])), "a hash came twice");
    for threads in [2, 3, 8] { assert_eq!(run(threads), one, "{threads} threads"); }
}
/// Her random numbers are hers: where nobody can touch anybody, neither what others do nor that
/// there are others moves her. Where they can, some of them are held or let go by who is there.
#[test]
fn an_ant_does_not_depend_on_who_is_updated_before_her() {
    let quiet = AtRandom { stop: 0.5, leave: 0.5, dig: 0.0, drop: 0.0, hold: 0.5, touch: 0.0 };
    let path = |gone: &[u32], gap: f64| {
        let mut w = small_world(Res::Half, 20, 5, 1);
        w.params.contact_gap = gap;
        for id in gone { assert_eq!(w.remove(*id).unwrap().id, *id); }
        w.run(1200, 1, &quiet, |_| {});
        w.ants().iter().map(|a| (a.id, a.pose.middle)).collect::<Vec<_>>()
    };
    let moved = |gap: f64| {
        let (all, some) = (path(&[], gap), path(&[0, 7, 12], gap));
        assert_eq!(some.len(), all.len() - 3);
        some.iter().filter(|a| !all.contains(a)).count()
    };
    // Outlines would have to lie 0.94 mm inside each other, which they never do.
    assert_eq!(moved(-2.0 * Params::default().body_r), 0);
    assert!(moved(1.0) > 0);
}
#[test]
fn an_id_is_never_used_again() {
    let mut w = small_world(Res::Mm1, 10, 5, 1);
    let last = w.ants().last().unwrap().id;
    w.remove(last).unwrap();
    assert!(w.remove(last).is_none());
    assert!(w.add([32.0, 50.0, 40.5]).unwrap() > last);
}
/// One bit, wherever it is, shows in the hash.
#[test]
fn the_hash_sees_everything() {
    let w = small_world(Res::Half, 10, 5, 1);
    let one = w.hash();
    assert_eq!(small_world(Res::Half, 10, 5, 1).hash(), one);
    assert_ne!(small_world(Res::Half, 10, 6, 1).hash(), one);
    let mut x = small_world(Res::Half, 10, 5, 1);
    x.tick += 1;
    assert_ne!(x.hash(), one);
    // Soil moved from one place to another, all totals the same.
    let mut h = vec![];
    for at in [[20.0, 20.0, 39.9], [20.5, 20.0, 39.9]] {
        let mut s = Store::new(Shape::new(Res::Half, [32, 32], 40, 16, None), 1.0);
        let plan = s.plan_dig(formica_core::units::fine(at), 1).unwrap();
        s.carry_out(&plan);
        let mut k = formica_core::hash::Hash::NEW;
        s.hash(&mut k);
        h.push(k.value());
    }
    assert_ne!(h[0], h[1]);
}

/// Gate 2.7, short: a drawn wait against a roll in every tick, while who is beside her keeps
/// changing. The whole of it is `examples/gates_rest.rs`.
#[test]
fn rest_schedule_matches_per_tick_rates() {
    let (a, b) = rests(20_000, 1);
    let (p_time, p_kind) = compare(&a, &b);
    assert!(p_time > 0.001 && p_kind > 0.001, "{p_time} {p_kind}");
    // And the test can fail: rates 5% higher are found out.
    let (a, c) = std::thread::scope(|s| {
        let (a, c) = (s.spawn(|| one_way(true, 100_000, 1, 1.0)), s.spawn(|| one_way(false, 100_000, 2, 1.05)));
        (a.join().unwrap(), c.join().unwrap())
    });
    assert!(compare(&a, &c).0 < 0.001);
}
include!("shared/rests.rs");

