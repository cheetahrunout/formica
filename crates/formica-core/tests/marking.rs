//! Marks on surfaces (step 5.4; spec 04, *Lessons*).
use formica_core::{draw::*, edit::*, field::*, marks::*, nest, params::*, random::*, store::*, units::*, vec::*, world::*};
include!("shared/marks.rs");

/// `deposit_is_per_distance_walked`, `field_is_a_density_not_a_cell_value`: the middle of a
/// strip holds what was laid per mm over its width, at any heading, on a slope and in steps of
/// any length; and all of it together is what was laid per mm. Elements of 2 mm hold it all, but
/// a strip of 2.5 mm is no wider than they are: its middle reads 22% low.
#[test]
fn a_strip_has_the_density_that_was_laid() {
    for res in Res::ALL { for field_res in [2.0, 1.0, 0.5] {
        if field_res < res.mm() { continue; }
        for (what, slope) in [("flat", 0.0), ("30 degrees", 30.0f64), ("45 degrees", 45.0)] {
            let r = ramp(res, field_res, slope);
            for step in [0.05, 0.3667] {
                for k in 0..12 {
                    let x = r.density(k as f64 * 0.55 + 0.1, step);
                    let as_it_should = if field_res == 2.0 { (0.65..0.85).contains(&x.mean) } else { (x.mean - 1.0).abs() < 0.03 && x.spread < 0.05 };
                    assert!(as_it_should, "{what}, {res:?}, elements of {field_res}, heading {k}, steps of {step}: {x:?}");
                    // One strip in wide elements has a little more or less by where it falls: 1.004 on average.
                    if slope == 0.0 { assert!((x.all - 1.0).abs() < if field_res == 2.0 { 0.05 } else { 0.02 }, "{res:?}, elements of {field_res}, heading {k}, steps of {step}: {x:?}"); }
                }
            }
        }
    }}
}
/// A mark on the floor of a gallery is not on the ceiling of the one below, 1 mm of soil away.
#[test]
fn marks_do_not_go_through_walls() {
    for res in Res::ALL { for up in 0..4 {
        let z = up as f64 * 0.25;
        if (z / res.mm()).fract() != 0.0 { continue; }
        let p = Params { home_evap: 2820.0, ..Params::default() };
        let mut s = Store::new(Shape::new(res, [32, 32], 24, 8, None), 1.0);
        nest::open(&mut s, [4.0, 12.0, 8.0], [28.0, 20.0, 18.0], |q| q[0] > 4.0 && q[0] < 28.0 && q[1] > 12.0 && q[1] < 20.0 && (q[2] > 10.0 + z && q[2] < 12.0 + z || q[2] > 13.0 + z && q[2] < 16.0 + z));
        let f = Field::new(&s, 1.2, 1);
        let mut m = Marks::new(&s.shape, &p);
        let at = |x: f64, z: f64| [x as f32, 16.1, z as f32];
        let mut dabs = vec![];
        for k in 0..40 { m.strip(&f, at(8.0 + k as f64 * 0.4, 13.0 + z), at(8.4 + k as f64 * 0.4, 13.0 + z), [0.0, 0.0, 1.0], &mut dabs); }
        m.lay(&s, &dabs, &[0.0, 1.0, 0.0, 0.0, 0.0], 1);
        let (floor, below) = (m.read(at(16.0, 13.0 + z), [0.0, 0.0, 1.0], Mark::Home), m.read(at(16.0, 12.0 + z), [0.0, 0.0, -1.0], Mark::Home));
        assert!((floor - 0.4).abs() < 0.03 && below == 0.0, "{res:?}, {z}: {floor} and {below}");
        m.check(&s).unwrap();
    }}
}
/// `a_mark_decays_exactly_to_a_tenth_of_its_threshold`, over the whole range of decay times
/// (OPEN-DECISIONS X15), and in one pass as in many.
#[test]
fn a_mark_decays_exactly_to_a_tenth_of_its_threshold() {
    for tau in [37.0, 98.0, 2820.0, 28200.0] {
        for (pass, got, exact) in decays(tau) { assert!((got / exact - 1.0).abs() < 0.01, "decay time {tau}, a pass every {pass} s: {got:.6}, should be {exact:.6}"); }
    }
}
/// `one_tick_of_every_deposit_is_kept`, for the smallest there is: a tick of one ant's presence.
#[test]
fn one_tick_of_every_deposit_is_kept() {
    let (got, exact) = one_tick_of_use(400_000);
    assert!((got / exact - 1.0).abs() < 0.02, "{got} steps, should be {exact}");
    // And of a mark laid by walking, a hundredth of a step at a time.
    let (got, exact) = small_deposits(200_000);
    assert!((got / exact - 1.0).abs() < 0.05, "{got} steps, should be {exact}");
}
/// The use mark is ants per mm2: one ant who never leaves makes 1 over an element of 1 mm2.
#[test]
fn the_use_mark_counts_ants() {
    let (m, day) = use_of(1.0, 120);
    assert!((m - 1.0).abs() < 0.001, "{m} after {day} days");
    // After `USE_TAU` days without her a share of 1/e is left.
    assert!((use_of(0.25, 120).0 - 0.25).abs() < 0.001);
}
/// A mark that is being laid holds the level it should, also between passes, however short its
/// decay time. At `DECAY_PASS` for all, 60 s, one of 37 s was 22% too strong.
#[test]
fn a_mark_laid_at_an_even_pace_holds() {
    for tau in [37.0, 98.0] { let (mean, wave) = holds(tau); assert!((mean - 1.0).abs() < 0.01 && wave < 1.1, "decay time {tau}: {mean:.4} of what it should be, highest over lowest {wave:.3}"); }
}
#[test]
fn a_trail_ends_when_nobody_walks_it_and_holds_when_they_do() {
    for tau in [98.0, 2820.0] {
        let t = trail(tau);
        // It ends within a pass of when an exact one would, and leaves nothing behind.
        assert!((t.ends / t.should_end - 1.0).abs() < 0.02 + 60.0 / t.should_end, "{t:?}");
        assert!(t.empty_after.is_finite() && t.bricks_left == 0, "{t:?}");
        // Someone passes a little more often than it needs, or a little less.
        assert!(t.least_when_kept_up > 1.0 && t.least_when_not < 1.0, "{t:?}");
    }
}
/// T-INV-14 in a run: every edit takes its marks with it and new surface starts at 0.
#[test]
fn surface_that_is_dug_or_buried_takes_its_marks() {
    let busy = AtRandom { stop: 0.5, leave: 0.5, dig: 2.0, drop: 2.0, hold: 0.0, touch: 0.0 };
    for res in Res::ALL {
        let mut w = small_world(res, 40, 21, 1);
        w.run(4000, 1, &busy, |w| if w.tick % 50 == 0 { w.check().unwrap(); });
        let t = |m: Mark| w.marks.tally[m as usize];
        assert!(t(Mark::Home).lost > 0 && t(Mark::Trail).lost > 0 && t(Mark::Home).gone > 0 && t(Mark::Count).lost > 0, "{res:?}: {:?}", w.marks.tally);
        // Every ant-tick there was has been counted, but for those at rest now.
        assert!(w.marks.of(Mark::Dug).count() > 20);
        let there: u64 = w.ants().len() as u64 * w.tick;
        assert!(t(Mark::Count).laid <= there && t(Mark::Count).laid as f64 > 0.95 * there as f64, "{} of {there}", t(Mark::Count).laid);
    }
}
/// What an edit does to one element: half its surface gone, half its mark gone.
#[test]
fn a_mark_goes_with_its_share_of_the_surface() {
    let p = Params { home_evap: 2820.0, ..Params::default() };
    let mut s = Store::new(Shape::new(Res::Quarter, [32, 32], 24, 8, None), 1.0);
    let mut m = Marks::new(&s.shape, &p);
    let cell = [16, 16, 24];
    m.lay(&s, &[Dab { cell, share: 1.0 }], &[0.0, 0.5, 0.0, 0.0, 0.0], 3);
    let before = m.value(cell, Mark::Home);
    // A voxel of spoil on the ground covers one of the sixteen faces and brings five new ones.
    let on = Plan { act: Act::Drop, places: vec![([65, 65, 96], Res::Quarter.units())] };
    let done = s.carry_out(&on);
    assert_eq!(done.flips.len(), 1);
    m.changed(&s, &done.flips, None);
    let after = m.value(cell, Mark::Home);
    assert_eq!((before, after), (200_000, 200_000 * 15 / 20));
    assert_eq!(m.tally[Mark::Home as usize].lost, 50_000);
    m.check(&s).unwrap();
}
/// `home_mark_stays_below_its_cap_when_all_walk`, at 44 mm2 of surface for each and the longest
/// decay time. Five minutes, in which the element that gets most is one by chance: so all but a
/// thousandth are tested here, and all of them in the gate.
#[test]
fn home_mark_stays_below_its_cap_when_all_walk() {
    let h = all_walk(Res::Half, 300.0, 7);
    // Some go into the shaft, where more elements than one share a mm2.
    assert!((h.per_mm - 1.0).abs() < 0.06, "{h:?}");
    assert!(h.busiest[2] * h.rate * 28_200.0 < Params::default().home_max, "{h:?}");
}
#[test]
#[should_panic(expected = "has no value yet")]
fn a_mark_without_a_decay_time_is_not_laid() {
    let s = Store::new(Shape::new(Res::Mm1, [32, 32], 24, 8, None), 1.0);
    Marks::new(&s.shape, &Params::default()).lay(&s, &[Dab { cell: [16, 16, 24], share: 1.0 }], &[0.0, 1.0, 0.0, 0.0, 0.0], 1);
}
