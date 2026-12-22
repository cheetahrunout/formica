//! Can she walk? The quick form of gates 2.2, 2.3 and 2.6; the whole of them is
//! `examples/gates_walk.rs`, and what it printed is in `experiments/gates/5.2-walk.txt`.
mod fixtures;
use fixtures::*;
use formica_core::{params::*, units::Res, walk::*};

/// How many of 40 ants get there in each of three placements of the grid.
fn reach(case: Case, up: bool, rough: bool, res: Res) -> Vec<usize> {
    side_by_side(&[0, 5, 9], |place| walkers(Row { case, up, rough, text: "" }, res, place).0.iter().flatten().count())
}
#[test]
fn worker_turns_a_corner_at_1_7_mm() {
    for rough in [false, true] { assert_eq!(reach(Case::Bend, true, rough, Res::Quarter), [40; 3]); assert_eq!(reach(Case::Bend, true, rough, Res::Half), [40; 3]); }
}
#[test]
fn worker_reverses_in_a_dead_end() {
    for rough in [false, true] { assert_eq!(reach(Case::DeadEnd, true, rough, Res::Quarter), [40; 3]); assert_eq!(reach(Case::DeadEnd, true, rough, Res::Half), [40; 3]); }
}
/// T-1-03, in the sizes that decide it.
#[test]
fn a_tunnel_narrower_than_a_body_is_not_entered() {
    for res in [Res::Quarter, Res::Half] { for d in [0.5, 0.7] { assert_eq!(reach(Case::In(d), false, false, res), [0; 3], "{d} mm at {res:?}"); } }
    for d in [1.2, 2.0, 3.0] { assert_eq!(reach(Case::In(d), false, false, Res::Quarter), [40; 3], "{d} mm"); }
    for d in [1.7, 2.0, 3.0] { assert_eq!(reach(Case::In(d), true, false, Res::Half), [40; 3], "{d} mm"); }
}
#[test]
fn everyone_leaves_the_founding_chamber() {
    for res in Res::ALL { for case in [Case::Chamber, Case::Queen] {
        let n = walkers(Row { case, up: false, rough: false, text: "" }, res, CENTRED).0.iter().flatten().count();
        assert!(n >= 36, "{n} of 40 at {res:?}");
    }}
}
/// Gate 2.3: her antennae do not read the gallery next door through 1 mm of soil.
#[test]
fn antennae_stay_in_the_tunnel() {
    let p = Params::default();
    for res in [Res::Quarter, Res::Half] { let mut read = 0; for place in 0..4 {
        let fix = dug(res, place, false, BAND, [-12.0, -2.0, -2.0], [12.0, 4.7, 2.0], |q| q[0].abs() < 12.0 && (q[1] * q[1] + q[2] * q[2] <= 0.7225 || (q[1] - 2.7).powi(2) + q[2] * q[2] <= 0.7225));
        let b = Body::worker(&p, res);
        for who in 0..100 {
            let Some(a) = Ant::put(&fix.f, &b, fix.put([0.0, 0.1, -0.2]), None, place, who) else { continue };
            for e in fix.f.antennae(&b, &a.pose, p.sens_d as f32, p.sens_a as f32) { read += 1; assert!(fix.from(e.at)[1] < 1.35, "read across the wall at {res:?}"); }
        }
    } assert!(read >= 300, "{read} readings at {res:?}"); }
}
