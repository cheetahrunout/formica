//! Loose spoil (step 5.6): that settling stops, forgets nothing, loses nothing, and stands at
//! the slope it is told to.
include!("shared/heaps.rs");

/// Against the figures the review's script gave (evidence/results/S-settling.txt): the slope
/// within 2 degrees of them, and about as many moves.
#[test]
fn a_heap_stands_at_its_angle_of_repose() {
    for (res, repose, bulk, pellets, slope, moves) in [(Res::Quarter, 34.0, 1.0, 250, 34.7, 34.2), (Res::Quarter, 40.0, 1.3, 250, 39.7, 50.3), (Res::Quarter, 45.0, 1.0, 250, 45.7, 37.1), (Res::Half, 40.0, 1.0, 900, 41.7, 5.0), (Res::Mm1, 40.0, 1.0, 3500, 42.4, 1.04)] {
        let h = heap(res, repose, bulk, pellets);
        println!("{res:?} {repose} {bulk}: {:.1} degrees, {:.1} mm high, {:.1} moves a pellet, {:.2} mm off", h.slope, h.height, h.moves, h.off);
        assert!((h.slope - slope).abs() < 2.0 && (h.moves / moves - 1.0).abs() < 0.15 && h.off < 0.3, "{res:?} {repose}: {:.1} {:.1} {:.2}", h.slope, h.moves, h.off);
    }
}
/// Digging and dropping at random in a gallery 3 mm wide, among bodies that come and
/// go: after every tick a look at every voxel finds nothing that could move and is not on the
/// list, no unit is astray, and when all have gone nothing hangs.
#[test]
fn nothing_is_forgotten_and_nothing_hangs() {
    let one = |res: Res, bulk: f64| {
        let mut b = Bare::new(res, 24, 16, 16, bulk, 40.0);
        b.open([6.0, 10.0, 9.0], [18.0, 13.0, 13.0], |q| q[0] > 6.0 && q[0] < 18.0 && q[1] > 10.0 && q[1] < 13.0 && q[2] > 9.0 && q[2] < 13.0);
        b.open([11.0, 11.0, 12.0], [13.0, 13.0, 16.0], |q| (q[0] - 12.0).hypot(q[1] - 12.0) < 1.0);
        let (mut held, mut waited, mut hung) = (0i64, 0, 0);
        // At 1 mm a pellet is a quarter of a voxel, and little moves.
        for k in 0..if res == Res::Mm1 { 6000 } else { 1500u64 } {
            let r = |j: u64, a: f64, z: f64| a + (z - a) * share(spread(j + 40, k));
            // Every other time beside one of them, if there is one.
            let at = match b.bodies.get(k as usize % 12) { Some((_, c)) => [c[0] + r(0, -1.5, 1.5), c[1] + if k % 4 < 2 { 0.9 } else { -0.9 }, 12.0], None => [r(0, 7.0, 17.0), r(1, 9.0, 14.0), r(2, 9.0, 18.0)] };
            if held > 0 && spread(50, k) % 5 < 3 { held -= b.drop(at) as i64; } else { held += b.dig(at) as i64; }
            // One of six lies somewhere for sixty ticks, on whatever is there.
            b.moved = k % 10 == 0;
            if b.moved {
                let who = (k / 10 % 6) as u32;
                b.bodies.retain(|x| x.0 != who);
                let k = res.per_mm();
                let place = (0..12).map(|i| [r(3, 8.0, 16.0), r(4, 10.5, 12.5), 9.6 + 0.25 * i as f64])
                    .find(|c| !(5 * k..19 * k).any(|x| (5 * k..19 * k).any(|y| (8 * k..14 * k).any(|z| b.s.is_solid([x, y, z]) && is_in(&b.s, *c, [x, y, z])))));
                if let Some(c) = place { b.bodies.push((who, c)); }
            }
            b.settle();
            if k % 3 == 0 { b.check().unwrap_or_else(|e| panic!("{res:?} {bulk}, tick {k}: {e}")); }
            assert_eq!((b.s.stock().sum(), b.s.stock().carried), (0, held * PELLET as i64));
            waited += b.loose.len();
            hung += b.hanging();
        }
        assert!(b.moves > 100 && waited > 20, "{res:?} {bulk}: {} moves, {waited} waited", b.moves);
        b.bodies.clear();
        b.moved = true;
        b.rest();
        println!("{res:?} {bulk}: {} moves, {waited} waited, {hung} hung", b.moves);
        assert_eq!((b.loose.len(), b.hanging()), (0, 0));
        assert_eq!(b.s.recount(held as u32), b.s.stock());
        b.check().unwrap();
    };
    std::thread::scope(|s| for res in Res::ALL { for bulk in [1.0, 1.3] { s.spawn(move || one(res, bulk)); } });
}
/// Spec 17 step 11: what lies over her stays up while she is there, and comes down when she goes.
#[test]
fn no_spoil_hangs_after_an_ant_leaves() {
    for res in [Res::Half, Res::Quarter] { for bulk in [1.0, 1.3] {
        let mut b = Bare::new(res, 32, 8, 24, bulk, 40.0);
        for k in 0..160 { b.drop([14.0 + 0.5 * (k % 9) as f64, 15.0 + 0.5 * (k / 9 % 5) as f64, 20.0]); b.rest(); }
        // The place she lies in is dug out from under it, and she is in it before anything moves.
        let she = [16.0, 16.0, 8.6];
        let k = res.per_mm();
        let hers: Vec<Vox> = (12 * k..20 * k).flat_map(|x| (12 * k..20 * k).flat_map(move |y| (8 * k..11 * k).map(move |z| [x, y, z]))).filter(|v| is_in(&b.s, she, *v)).collect();
        for v in &hers { while b.s.held(*v) != Held::NONE { let m = res.middle(*v).map(|x| x as f64 / FINE as f64); assert!(b.dig(m)); } }
        b.bodies.push((7, she));
        b.rest();
        b.check().unwrap();
        b.moved = false;
        let (waiting, hanging) = (b.loose.len(), b.hanging());
        assert!(hers.iter().all(|v| b.s.held(*v) == Held::NONE) && hanging > 0, "{res:?} {bulk}: {hanging}");
        // Nobody has moved, so nothing is even looked at.
        assert_eq!((b.settle(), b.loose.len()), (0, waiting));
        assert!(waiting > 0, "{res:?} {bulk}");
        b.bodies.clear();
        b.moved = true;
        assert!(b.rest() > 0);
        assert_eq!((b.loose.len(), b.hanging()), (0, 0));
        println!("{res:?} {bulk}: {waiting} waited, {hanging} hung");
    }}
}
/// A wall one voxel thick that runs from corner to corner holds spoil back.
#[test]
fn spoil_does_not_pass_an_edge() {
    for res in Res::ALL {
        let k = res.per_mm();
        let mut b = Bare::new(res, 32, 16, 16, 1.0, 40.0);
        // Two pits, the one beyond the wall deeper.
        b.open([4.0, 4.0, 4.0], [28.0, 28.0, 16.0], |q| {
            let v = [0, 1].map(|i| (q[i] * k as f64).floor() as i32);
            q[0] > 4.0 && q[0] < 28.0 && q[1] > 4.0 && q[1] < 28.0 && v[0] + v[1] != 32 * k && q[2] > if v[0] + v[1] < 32 * k { 10.0 } else { 4.0 }
        });
        for i in 0..600 { b.drop([11.0 + 0.5 * (i % 8) as f64, 11.0 + 0.5 * (i / 8 % 8) as f64, 15.0]); b.rest(); if b.s.is_solid([15 * k, 15 * k, 15 * k]) { break; } }
        let beyond = b.s.changed_bricks().flat_map(|c| (0..512).map(move |i| [c[0] * 8 + (i & 7), c[1] * 8 + (i >> 3 & 7), c[2] * 8 + (i >> 6)])).filter(|v| v[0] + v[1] > 32 * k && v[2] < 16 * k && b.s.held(*v).spoil > 0).count();
        assert!(b.moves > 100, "{} moves", b.moves);
        assert_eq!(beyond, 0, "{res:?}");
    }
}
/// Two pits that meet at an edge, and spoil two steps back from it in the shallow one: when one of
/// the two corners goes, the way past it is open, and the spoil takes it.
#[test]
fn an_edge_that_opens_lets_spoil_past() {
    let mut b = Bare::new(Res::Mm1, 24, 16, 8, 1.0, 40.0);
    // The way: [11, 11] to [13, 13], where it is deep, past [12, 13] and [13, 12]; all else is soil.
    b.open([11.0, 11.0, 4.0], [14.0, 14.0, 16.0], |q| { let v = q.map(|x| x.floor() as i32); v[2] < 16 && (v[0] == v[1] && v[2] >= if v[0] == 13 { 4 } else { 12 } || [v[0], v[1]] == [11, 12] && v[2] >= 12) });
    for _ in 0..2 { assert!(b.drop([11.5, 11.5, 15.0])); }
    b.rest();
    let at = |b: &Bare, v: Vox| b.s.held(v).spoil;
    assert_eq!(at(&b, [11, 11, 12]), 2 * PELLET);
    b.check().unwrap();
    // The corner at [12, 13] goes, down to the level they lie at, a pellet at a time.
    while b.s.is_solid([12, 13, 12]) { assert!(b.dig([12.5, 13.5, 12.5])); }
    b.check().unwrap();
    b.rest();
    assert_eq!((at(&b, [11, 11, 12]), at(&b, [13, 13, 4])), (0, 2 * PELLET));
}
/// `SETTLE_MAX`: what one tick does not get to, the next one does, and it comes to the same.
#[test]
fn a_tick_makes_so_many_moves_and_no_more() {
    let run = |most: u64| {
        let mut b = Bare::new(Res::Half, 32, 8, 24, 1.0, 40.0);
        // As many as go on one spot with nothing sliding.
        assert!((0..80).filter(|k| b.drop([16.0 + 0.1 * (k % 7) as f64, 16.0, 30.0])).count() > 30);
        let (mut ticks, mut moves) = (0, 0);
        loop {
            b.settle_at_most(most);
            ticks += 1;
            assert!(b.moves - moves <= most);
            if b.moves == moves { break; }
            moves = b.moves;
        }
        b.check().unwrap();
        (ticks, moves, b.full, b.hanging())
    };
    let (few, many) = (run(5), run(256));
    println!("{few:?} {many:?}");
    assert!(few.0 > 10 && few.2 > 10 && few.3 == 0 && many.0 == 2 && many.2 == 0);
}
