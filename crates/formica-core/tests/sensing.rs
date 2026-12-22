//! What an ant senses (step 5.5): contact, open sky, the passages around her, the way ahead,
//! the ground at her head. Each against a plainer way of finding the same.
mod fixtures;
use fixtures::{dug, Fix, CENTRED, FACES};
use formica_core::{draw::*, edit::Act, marks::Mark, params::*, patch::Rise::*, patch::*, random::*, rest::Rates, senses::*, store::*, units::Res, vec::*, world::*};

const BUSY: AtRandom = AtRandom { stop: 0.5, leave: 0.5, dig: 0.5, drop: 0.5, hold: 0.5, ..AtRandom::NOTHING };
fn world(f: Fix) -> World { World::new(f.s, Params::default(), 1, 1) }
fn solid(s: &Store, p: P) -> bool { let v = p.map(|x| (x as f64 / s.shape.res.mm()).floor() as i32); s.shape.holds(v) && s.is_solid(v) }
/// Walking, she wishes the same in every tick; staying, nothing happens to her.
struct Always(Wish);
impl Program for Always {
    fn walks(&self, _: &Ant, _: &Senses, _: &Params, _: &Chance) -> Wish { self.0 }
    fn rates(&self, _: &Ant, _: &Params) -> Rates { Rates::default() }
    fn happens(&self, _: &Ant, _: usize) -> Wish { Wish::default() }
}
fn dig() -> Always { Always(Wish { act: Some(Act::Dig), stay: true, ..Wish::default() }) }
fn len(v: P) -> f32 { dot(v, v).sqrt() }

/// Every pair in a crowded nest, all the while it is dug: by points along both bodies, and by
/// what the voxels say lies between them.
#[test]
fn contact_is_the_gap_between_outlines() {
    for res in Res::ALL {
        let p = Params::default();
        let mut w = small_world(res, 260, 4, 2);
        let (r, arm) = (p.body_r as f32, (p.body_len / 2.0 - p.body_r) as f32);
        let (mut touching, mut walled, mut apart) = (0, 0, 0);
        for _ in 0..4 {
            w.run(150, 2, &BUSY, |_| {});
            for a in w.ants() {
                let got = w.senses(a.id, |_, s| s.touching().to_vec());
                assert!(got.windows(2).all(|x| x[0] < x[1]) && !got.contains(&a.id));
                for b in w.ants().iter().filter(|b| b.id != a.id && len(sub(a.pose.middle.at, b.pose.middle.at)) < 6.0) {
                    let along = |x: &Ant, k: i32| madd(x.pose.middle.at, x.pose.middle.way, arm * (k as f32 / 30.0 - 1.0));
                    let (gap, p, q) = (0..=60).flat_map(|i| (0..=60).map(move |j| (i, j))).map(|(i, j)| { let (p, q) = (along(a, i), along(b, j)); (len(sub(p, q)) - 2.0 * r, p, q) }).min_by(|x, y| x.0.total_cmp(&y.0)).unwrap();
                    // Too near the limit for points 0.05 mm apart to tell.
                    if (gap - 1.0).abs() < 0.02 { continue; }
                    // How much of the ball of 0.3 mm halfway is ground.
                    let half = mul(add(p, q), 0.5);
                    let ground = (0..343).map(|k| [k % 7, k / 7 % 7, k / 49].map(|x| (x - 3) as f32 * 0.1)).filter(|d| len(*d) <= 0.301).fold((0, 0), |n, d| (n.0 + solid(&w.store, add(half, d)) as i32, n.1 + 1));
                    if gap > 1.0 { apart += 1; assert!(!got.contains(&b.id)); }
                    else if ground.0 == 0 || gap <= 0.0 { touching += 1; assert!(got.contains(&b.id), "{res:?} {gap} {:?} {:?}", a.pose.middle, b.pose.middle); }
                    else if ground.0 == ground.1 { walled += 1; assert!(!got.contains(&b.id), "{res:?} through ground"); }
                    assert_eq!(got.contains(&b.id), w.senses(b.id, |_, s| s.touching().contains(&a.id)), "only one of them feels it");
                }
            }
        }
        println!("{res:?}: {touching} in contact, {apart} not, {walled} with a wall between");
        assert!(touching > 300 && apart > 300);
    }
}
/// The gallery next door is out of touch, though it is nearer than `CONTACT_GAP`.
#[test]
fn nobody_touches_through_a_wall() {
    for res in Res::ALL { for wall in [0.0, 1.0] {
        let mut ids = vec![];
        let f = dug(res, FACES, false, 1.2, [-8.0, -3.0, 0.0], [8.0, 4.0, 2.0], |q| q[0].abs() < 8.0 && q[2] > 0.0 && q[2] < 2.0 && (-3.0..4.0).contains(&q[1]) && !(0.0..wall).contains(&q[1]));
        // On either side of the wall, or side by side on the floor.
        let at = [1.0, -1.0].map(|side| f.put(if wall > 0.0 { [0.0, 0.5 + side * 0.97, 1.0] } else { [0.0, 0.5 + side * 0.9, 0.47] }));
        let mut w = world(f);
        w.params.contact_gap = 1.5;
        for a in at { ids.push(w.add_facing(a, [1.0, 0.0, 0.0]).unwrap()); }
        let gap = len(sub(w.ants()[0].pose.middle.at, w.ants()[1].pose.middle.at)) - 0.94;
        assert!((0.8..1.1).contains(&gap), "{gap}");
        for id in ids { assert_eq!(w.senses(id, |_, s| s.touching().len()), (wall == 0.0) as usize, "{res:?}, {gap}"); }
    }}
}
/// Spec 19 steps 4 and 6a. Nobody tells a sleeping ant who comes to touch her or goes, by walking, falling, being
/// born or taken away; still she leaves as often as those who touch her in each tick let her.
#[test]
fn a_sleeping_ant_leaves_as_often_as_her_company_lets_her() {
    let one = |res: Res, seed: u64| {
        let mut w = small_world(res, 160, seed, 1);
        let q = AtRandom { stop: 1.0, leave: 1.0, hold: 1.0, dig: 0.2, drop: 0.2, ..AtRandom::NOTHING };
        // By the rates; as if she felt nobody; and what happened.
        let (mut want, mut alone, mut got, mut felt) = (0.0, 0.0, 0u64, 0u64);
        let chance = |n: usize| 1.0 - libm::exp(-TICK / (1.0 + n as f64));
        let look = |w: &World| -> Vec<(u32, usize)> { w.ants().iter().filter(|a| a.stays).map(|a| (a.id, w.senses(a.id, |_, s| s.touching().len()))).collect() };
        for part in 0..30 {
            let mut before = look(&w);
            w.run(60, 1, &q, |w| {
                for (id, n) in &before {
                    (want, alone, felt) = (want + chance(*n), alone + chance(0), felt + (*n > 0) as u64);
                    got += !w.ants().iter().find(|a| a.id == *id).unwrap().stays as u64;
                }
                before = look(w);
            });
            // Someone goes, and someone comes.
            let id = w.ants()[part].id;
            let at = w.remove(id).unwrap().pose.middle.at;
            w.add(at);
        }
        assert!(felt > 10_000, "{felt}");
        (want, alone, got)
    };
    let all: Vec<_> = std::thread::scope(|s| {
        let t: Vec<_> = Res::ALL.into_iter().flat_map(|r| [6, 7].map(|seed| s.spawn(move || one(r, seed)))).collect();
        t.into_iter().map(|t| t.join().unwrap()).collect()
    });
    let (want, alone, got) = all.into_iter().fold((0.0, 0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2 as f64));
    println!("left {got} times; {want:.0} by the rates; {alone:.0} if she felt nobody");
    assert!((got - want).abs() < 3.5 * want.sqrt(), "{got} against {want}");
    assert!((got - alone).abs() > 10.0 * alone.sqrt(), "{got} against {alone}: this could not fail");
}
/// Company holds her: the longer the more of them, by as much as the rate says.
#[test]
fn a_nestmate_in_contact_holds_her() {
    let rests = |company: bool| {
        let (mut ticks, mut ends) = (0, 0);
        for seed in 0..60 {
            let f = dug(Res::Half, FACES, true, 1.2, [0.0; 3], [0.0; 3], |_| false);
            let at = f.put([0.0; 3]);
            let mut w = World::new(f.s, Params::default(), seed, 1);
            // One who only sleeps, and one beside her.
            let a = w.add_facing(at, [1.0, 0.0, 0.0]).unwrap();
            if company { w.add_facing(add(at, [0.0, 1.5, 0.0]), [1.0, 0.0, 0.0]).unwrap(); }
            struct Sit;
            impl Program for Sit {
                fn walks(&self, _: &Ant, _: &Senses, _: &Params, _: &Chance) -> Wish { Wish { stay: true, ..Wish::default() } }
                fn rates(&self, me: &Ant, _: &Params) -> Rates { let mut r = Rates::default(); r.add_at_most(if me.id == 0 { 1.0 } else { 0.0 }); r }
                fn rate(&self, _: &Ant, s: &Senses, _: &Params, _: usize) -> f64 { 1.0 / (1.0 + 3.0 * s.touching().len() as f64) }
                fn happens(&self, _: &Ant, _: usize) -> Wish { Wish { stay: true, walk: 1e-3, ..Wish::default() } }
            }
            let mut was = w.ants()[0].pose.middle.at;
            w.run(6000, 1, &Sit, |w| { ticks += 1; let now = w.ants()[a as usize].pose.middle.at; if now != was { ends += 1; was = now; } });
        }
        ticks as f64 * TICK / ends as f64
    };
    let (alone, held) = (rests(false), rests(true));
    assert!((alone - 1.0).abs() < 0.05 && (held - 4.0).abs() < 0.4, "{alone} s alone, {held} s in company");
}

/// Spec 18 cue D gives these figures.
#[test]
fn open_sky_where_there_is_sky() {
    for res in Res::ALL {
        let shaft = |q: [f64; 3]| q[2] < 0.0 && q[2] > -30.0 && q[0].hypot(q[1]) < 1.5;
        let f = dug(res, CENTRED, true, 1.2, [-1.5, -1.5, -30.0], [1.5, 1.5, 0.0], shaft);
        let (open, lip, deep) = (f.put([12.0, 0.0, 0.47]), f.put([1.0, 0.0, -0.6]), f.put([1.0, 0.0, -25.0]));
        let sky = Sky::default();
        assert_eq!(sky.share(&f.f, open, 20.0), 1.0, "{res:?}");
        let x = sky.share(&f.f, lip, 20.0);
        assert!((0.3..0.7).contains(&x), "{x} at the lip, {res:?}");
        let x = sky.share(&f.f, deep, 20.0);
        assert!(x <= 0.05, "{x} in the shaft, {res:?}");
        let mut w = world(f);
        let ids = [open, deep].map(|p| w.add_facing(p, [0.0, 1.0, 0.1]).unwrap());
        assert_eq!(ids.map(|id| w.senses(id, |_, s| s.is_under_sky())), [false, false], "they have not looked yet");
        w.run(1, 1, &Always(Wish::default()), |_| {});
        assert_eq!(ids.map(|id| w.senses(id, |_, s| s.is_under_sky())), [true, false]);
    }
}
/// Against 3,000 rays walked through the voxels in small steps, from places in a pit with a hall
/// under one of its sides.
#[test]
fn open_sky_against_the_voxels() {
    for res in [Res::Half, Res::Quarter] {
        let pit = |q: [f64; 3]| q[2] < 0.0 && q[2] > -14.0 && (q[0].abs() < 8.0 && q[1].abs() < 6.0 || (0.0..20.0).contains(&q[0]) && q[1].abs() < 6.0 && q[2] < -7.0);
        let f = dug(res, 3, true, 1.2, [-8.0, -6.0, -14.0], [20.0, 6.0, 0.0], pit);
        let sky = Sky::default();
        let (mut off, mut worst, mut n, mut between) = (0.0f32, 0.0f32, 0, 0);
        for k in 0..60u32 {
            let u = |i| share(draw(4, k as u64, 0, Stream::Event, i));
            let at = f.put([28.0 * u(0) - 8.0, 12.0 * u(1) - 6.0, 14.4 * u(2) - 14.0]);
            if f.f.at(at).0 < 0.4 { continue; }
            let k_of = k;
            let clear = (0..3000).filter(|k| {
                let u = |i| share(draw(3, *k, k_of, Stream::Event, i));
                let (z, t) = (u(0), u(1) * std::f64::consts::TAU);
                let way = [((1.0 - z * z).sqrt() * t.cos()) as f32, ((1.0 - z * z).sqrt() * t.sin()) as f32, z as f32];
                (1..200).all(|i| !solid(&f.s, madd(at, way, i as f32 * 0.1)))
            }).count() as f32 / 3000.0;
            let got = sky.share(&f.f, at, 20.0);
            for least in [0.25, 0.5, 0.75] { assert_eq!(sky.is_open(&f.f, at, 20.0, least), got as f64 > least); }
            off += got - clear;
            worst = worst.max((got - clear).abs());
            between += (0.05..0.95).contains(&clear) as u32;
            n += 1;
        }
        println!("{res:?}: {n} places, {between} of them half covered; off by {:.3} on average, {worst:.3} at worst", off / n as f32);
        assert!(between >= 20 && (off / n as f32).abs() < 0.03 && worst < 0.2);
    }
}
/// Glass is not sky (spec 18, 3D notes): in a trench between the panes she sees what she would
/// between walls of soil.
#[test]
fn glass_is_not_sky() {
    let share = |thickness, y: f32| {
        let mut s = Store::new(Shape::new(Res::Half, [64, 48], 40, 24, thickness), 1.0);
        formica_core::nest::open(&mut s, [16.0, 19.0, 30.0], [48.0, 29.0, 40.0], |p| (16.0..48.0).contains(&p[0]) && (19.0..29.0).contains(&p[1]) && p[2] > 30.0);
        Sky::default().share(&formica_core::field::Field::new(&s, 1.2, 1), [32.0, y, 34.0], 20.0)
    };
    for y in [20.0, 24.0, 28.5] {
        let x = share(Some(10), y);
        assert_eq!(x, share(None, y));
        assert!((0.1..0.8).contains(&x), "{x}");
    }
}

/// A tube of radius `r` from the middle out to `to`.
fn tube(q: [f64; 3], to: [f64; 3], r: f64) -> bool {
    let t = (q.iter().zip(&to).map(|(a, b)| a * b).sum::<f64>() / to.iter().map(|b| b * b).sum::<f64>()).clamp(0.0, 1.0);
    (0..3).map(|k| (q[k] - t * to[k]).powi(2)).sum::<f64>() < r * r
}
/// What she finds where these tubes meet, come along the first of them.
fn around(res: Res, place: u64, tubes: &[([f64; 3], f64)]) -> Vec<Passage> {
    let f = dug(res, place, false, 1.2, [-14.0; 3], [14.0; 3], |q| tubes.iter().any(|(to, r)| tube(q, *to, *r)));
    // On the floor: on a wall the order is another one (spec 18, 3D notes).
    let mut places = (0..20).map(|k| { let back = 1.0 + 0.5 * (k / 5) as f64; f.put([tubes[0].0[0] / 12.0 * back, tubes[0].0[1] / 12.0 * back, -0.6 - 0.2 * (k % 5) as f64]) });
    let at = places.find(|p| f.f.at(*p).0 > 0.2 && f.f.stand(*p, [1.0, 0.0, 0.0], 0.47).up[2] > 0.8).unwrap();
    let way = [-tubes[0].0[0] as f32, -tubes[0].0[1] as f32, 0.0];
    let mut w = world(f);
    let id = w.add_facing(at, way).unwrap();
    w.senses(id, |_, s| s.passages(4.0))
}
#[test]
fn passages_are_counted_and_in_order() {
    let (west, east, north, south, up, down, thin) = (([-12.0, 0.0, 0.0], 1.5), ([12.0, 0.0, 0.0], 1.5), ([0.0, 12.0, 0.0], 1.5), ([0.0, -12.0, 0.0], 1.5), ([4.0, 0.0, 12.0], 1.5), ([4.0, 0.0, -12.0], 1.5), ([0.0, 12.0, 0.0], 0.35));
    const Q: f32 = std::f32::consts::FRAC_PI_2;
    // From behind her, turning left about her up as seen from there: south, ahead, north.
    let cases: [(&str, &[([f64; 3], f64)], &[(f32, Rise)]); 8] = [
        ("a passage", &[west, east], &[(0.0, Level), (2.0 * Q, Level)]),
        ("a dead end", &[west], &[(0.0, Level)]),
        ("a fork", &[west, north, south], &[(0.0, Level), (Q, Level), (3.0 * Q, Level)]),
        ("a side gallery", &[west, east, north], &[(0.0, Level), (2.0 * Q, Level), (3.0 * Q, Level)]),
        ("a cross", &[west, east, north, south], &[(0.0, Level), (Q, Level), (2.0 * Q, Level), (3.0 * Q, Level)]),
        ("a way up", &[west, up], &[(0.0, Level), (2.0 * Q, Up)]),
        ("a way down", &[west, down, south], &[(0.0, Level), (Q, Level), (2.0 * Q, Down)]),
        ("a crack she does not fit", &[west, east, thin], &[(0.0, Level), (2.0 * Q, Level)]),
    ];
    for res in Res::ALL { for place in [CENTRED, 3, 8] { for (name, tubes, want) in cases {
        let got = around(res, place, tubes);
        // Here the crack comes out one voxel wide, which is 1 mm, and she does fit.
        if name.starts_with("a crack") && res == Res::Mm1 && place == CENTRED { assert_eq!(got.len(), 3); continue; }
        assert_eq!(got.iter().map(|p| p.rise).collect::<Vec<_>>(), want.iter().map(|p| p.1).collect::<Vec<_>>(), "{name} at {res:?}, place {place}: {got:?}");
        for (g, w) in got.iter().zip(want) { assert!((g.turn - w.0).abs() < Q / 2.0, "{name} at {res:?}: {got:?}"); }
    }}}
}
/// Spec 18 cue E: a chamber is no junction, its gallery is a passage, and a gallery beyond a
/// wall is not there.
#[test]
fn passages_of_a_chamber_and_beside_a_wall() {
    for res in Res::ALL {
        let room = |q: [f64; 3]| q[0].abs() < 10.0 && q[1].abs() < 10.0 && q[2] > 0.0 && q[2] < 6.0 || q[0] > 9.0 && q[1].abs() < 1.5 && q[2] > 0.0 && q[2] < 3.0;
        let f = dug(res, CENTRED, false, 1.2, [-10.0, -10.0, 0.0], [16.0, 10.0, 6.0], room);
        let at = [f.put([0.0, 0.0, 0.5]), f.put([9.0, 0.0, 0.5])];
        let mut w = world(f);
        let n = at.map(|p| { let id = w.add_facing(p, [1.0, 0.0, 0.0]).unwrap(); w.senses(id, |_, s| s.passages(4.0).len()) });
        assert_eq!(n, [1, 2], "{res:?}");
        let f = dug(res, FACES, false, 1.2, [-12.0, -3.0, 0.0], [12.0, 3.0, 2.0], |q| q[0].abs() < 12.0 && q[2] > 0.0 && q[2] < 2.0 && q[1].abs() > 0.5 && q[1].abs() < 2.5);
        let at = f.put([0.0, 1.5, 0.47]);
        let mut w = world(f);
        let id = w.add_facing(at, [1.0, 0.0, 0.0]).unwrap();
        assert_eq!(w.senses(id, |_, s| s.passages(4.0).len()), 2, "{res:?}");
    }
}
/// Two in 4 mm of a tunnel 2 mm wide fill it (spec 16 step 18), but not if they are behind her
/// or in the gallery next door.
#[test]
fn the_way_ahead_is_full() {
    for res in Res::ALL {
        let f = |ahead: &[f64], other: f64| {
            let f = dug(res, FACES, false, 1.2, [-14.0, -1.0, 0.0], [14.0, 4.0, 2.0], |q| q[0].abs() < 14.0 && (q[2] - 1.0).hypot(q[1]) < 1.0 || q[0].abs() < 14.0 && (q[2] - 1.0).hypot(q[1] - 3.0) < 1.0);
            let (me, them) = (f.put([0.0, 0.0, 0.47]), ahead.iter().map(|x| f.put([*x, other, 0.47])).collect::<Vec<_>>());
            let mut w = world(f);
            let id = w.add_facing(me, [1.0, 0.0, 0.0]).unwrap();
            for t in them { w.add_facing(t, [1.0, 0.0, 0.0]).unwrap(); }
            w.senses(id, |_, s| s.is_full_ahead(4.0))
        };
        let got = [f(&[], 0.0), f(&[3.0], 0.0), f(&[2.5, 4.5], 0.0), f(&[2.5, 3.5, 4.5], 0.0), f(&[-2.5, -3.5, 1.0], 0.0), f(&[2.5, 3.5, 4.5], 3.0)];
        assert_eq!([got[0], got[1], got[3], got[4], got[5]], [false, false, true, false, false], "{res:?}: {got:?}");
    }
}
/// The ground at her head, counted voxel by voxel, before and after she has dug some.
#[test]
fn the_ground_at_her_head() {
    for res in Res::ALL {
        let f = dug(res, FACES, true, 1.2, [0.0; 3], [0.0; 3], |_| false);
        let at = f.put([0.0; 3]);
        let mut w = world(f);
        let id = w.add_facing(at, [1.0, 0.0, 0.0]).unwrap();
        let full = w.senses(id, |_, s| s.ground());
        assert!(full.soil > 0 && full.spoil + full.fill == 0);
        // A cap of the ball of 1.47 mm, whose middle is 0.47 mm above the ground.
        let cap = std::f64::consts::PI / 3.0 * (3.0 * 1.47 - 1.0) * 64000.0;
        assert!((full.soil as f64 / cap - 1.0).abs() < if res == Res::Quarter { 0.06 } else { 0.5 }, "{} of {cap} at {res:?}", full.soil);
        w.run(1, 1, &dig(), |_| {});
        assert_eq!(w.senses(id, |_, s| s.ground()).soil, full.soil - 16_000);
    }
}
/// Under the sky a steep slope slows her, underground none does (spec 16 step 11).
#[test]
fn steep_ground_slows_her_only_in_the_open() {
    // Along a slope of 60 degrees: one side of a wide pit, or the floor of a gallery.
    let went = |covered: bool| {
        let f = dug(Res::Quarter, FACES, true, 1.2, [-20.0, 0.0, -16.0], [20.0, 20.0, 0.0], |q| {
            let over = q[2] + q[1] * 3f64.sqrt();
            q[0].abs() < 20.0 && q[2] > -16.0 && over > 0.0 && if covered { over < 6.0 && q[2] < -5.0 } else { q[2] < 0.0 && q[1] < 20.0 }
        });
        let z = if covered { -10.0 } else { -4.0 };
        let at = f.put([-10.0, -z / 3f64.sqrt() + 0.4, z + 0.23]);
        let mut w = world(f);
        w.add_facing(at, [1.0, 0.0, 0.0]).unwrap();
        w.run(60, 1, &Always(Wish { walk: (w.params.speed * TICK) as f32, ..Wish::default() }), |_| {});
        let m = w.ants()[0].pose.middle;
        // Along one line of a slope made of voxels the way up is the same all along, and up to
        // 8 degrees off: what counts is what she feels.
        (len(sub(m.at, at)) as f64 / w.params.speed, formica_core::walk::slope_factor(m.up, &w.params) as f64)
    };
    let (open, covered) = (went(false), went(true));
    assert!((open.0 - open.1).abs() < 0.02 && open.1 < 0.6, "{open:?} in the open");
    assert!((covered.0 - 1.0).abs() < 0.02 && covered.1 < 0.6, "{covered:?} underground");
}
/// Spec 16 step 19a: by the way she has walked, and not by the ticks it took; and at once after
/// a fall.
#[test]
fn she_looks_about_her_every_few_mm() {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    struct Count(f32, AtomicU32);
    impl Program for Count {
        fn walks(&self, _: &Ant, s: &Senses, _: &Params, _: &Chance) -> Wish { self.1.fetch_add(s.looks() as u32, Relaxed); Wish { walk: self.0, ..Wish::default() } }
        fn rates(&self, _: &Ant, _: &Params) -> Rates { Rates::default() }
        fn happens(&self, _: &Ant, _: usize) -> Wish { Wish::default() }
    }
    for (walk, ticks) in [(0.05, 640), (0.2, 160), (0.4, 80)] {
        let f = dug(Res::Half, FACES, true, 1.2, [0.0; 3], [0.0; 3], |_| false);
        let at = f.put([-15.0, 0.0, 0.0]);
        let mut w = world(f);
        w.add_facing(at, [1.0, 0.0, 0.0]).unwrap();
        let p = Count(walk, AtomicU32::new(0));
        w.run(ticks, 1, &p, |_| {});
        assert!((15..=17).contains(&p.1.load(Relaxed)), "{:?} looks in 32 mm", p.1);
    }
}
/// Everyone digs at one place in one tick: each gets a pellet of her own, and who comes first
/// is not decided by age.
#[test]
fn two_never_take_the_same_soil() {
    for res in Res::ALL {
        let mut firsts = 0;
        for seed in 0..40 {
            let f = dug(res, FACES, true, 1.2, [0.0; 3], [0.0; 3], |_| false);
            let at = f.put([0.0; 3]);
            let mut w = World::new(f.s, Params::default(), seed, 1);
            for _ in 0..2 { w.add_facing(at, [1.0, 0.0, 0.0]).unwrap(); }
            let alike = w.ants()[0].pose.head.at;
            assert_eq!(alike, w.ants()[1].pose.head.at);
            let turn = |id| draw(seed, 0, id, Stream::Turn, 0);
            firsts += (turn(1) < turn(0)) as u32;
            w.run(1, 1, &dig(), |_| {});
            assert_eq!(w.seen.done[0], 2);
            assert_eq!(w.store.stock().soil, -32_000);
            w.check().unwrap();
        }
        assert!((8..=32).contains(&firsts), "{firsts} of 40");
    }
}
/// Spec 16 step 19, a sense for each.
#[test]
fn no_sense_reaches_beyond_its_radius() {
    let w = small_world(Res::Mm1, 4, 1, 1);
    let id = w.ants()[0].id;
    let p = Params::default();
    let refuses = |f: &dyn Fn(&Senses)| { let hook = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| w.senses(id, |_, s| f(s)))); hook.is_err() };
    let all: [(f64, &dyn Fn(&Senses, f64)); 3] = [
        (p.sens_d, &|s, r| { s.antennae(r).read(Mark::Home); }), (p.ahead_r, &|s, r| { s.is_full_ahead(r); }),
        (p.junction_r, &|s, r| { s.passages(r); })];
    for (most, sense) in all {
        assert!(!refuses(&|s| sense(s, most)));
        assert!(refuses(&|s| sense(s, most + 0.01)));
    }
}
