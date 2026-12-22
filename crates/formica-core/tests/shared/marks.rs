// Measurements of marks, shared by `tests/marking.rs` and `examples/gates_marks.rs`.

/// A plane through soil that falls along x by so many degrees, and marks on it.
struct Ramp { s: Store, f: Field, p: Params, at: P, up: P, along: P, side: P }
fn ramp(res: Res, field_res: f64, slope: f64) -> Ramp {
    let p = Params { home_evap: 2820.0, field_res, ..Params::default() };
    let mut s = Store::new(Shape::new(res, [64, 64], 40, 8, None), 1.0);
    let t = slope.to_radians();
    // Not on the faces of voxels, so that a slope is made of steps of every kind.
    let c = [32.13, 31.87, if slope == 0.0 { 40.0 } else { 25.17 }];
    if slope > 0.0 { nest::open(&mut s, [1.0, 1.0, 1.0], [63.0, 63.0, 40.0], |q| (q[0] - c[0]) * t.sin() + (q[2] - c[2]) * t.cos() > 0.0); }
    let f = Field::new(&s, 1.2, 1);
    let v = |x: f64, y: f64, z: f64| [x as f32, y as f32, z as f32];
    Ramp { s, f, p, at: v(c[0], c[1], c[2]), up: v(t.sin(), 0.0, t.cos()), along: v(t.cos(), 0.0, -t.sin()), side: v(0.0, 1.0, 0.0) }
}
/// The density read along the middle of a strip over what was laid, how much it varies along
/// it, and all there is over all that was laid (which holds on level ground: a slope has more
/// elements to the mm2).
#[derive(Debug)]
struct Read { mean: f64, spread: f64, all: f64 }
impl Ramp {
    fn density(&self, heading: f64, step: f64) -> Read {
        let mut m = Marks::new(&self.s.shape, &self.p);
        let way = add(mul(self.along, heading.cos() as f32), mul(self.side, heading.sin() as f32));
        let mut dabs = vec![];
        let n = (20.0 / step) as i32;
        let place = |k: i32| madd(self.at, way, (k as f64 * step - 10.0) as f32);
        for k in 0..n { dabs.clear(); m.strip(&self.f, place(k), place(k + 1), self.up, &mut dabs); m.lay(&self.s, &dabs, &[0.0, 0.082, 0.0, 0.0, 0.0], k as u64); }
        m.check(&self.s).unwrap();
        let laid = 0.082 / self.p.mark_strip_w;
        let x: Vec<f64> = (-60..=60).map(|k| m.read(madd(self.at, way, k as f32 * 0.1), self.up, Mark::Home) as f64 / laid).collect();
        let mean = x.iter().sum::<f64>() / x.len() as f64;
        let all = m.tally[Mark::Home as usize].laid as f64 * STEP * self.p.field_res * self.p.field_res / 0.082 / (n as f64 * step);
        Read { mean, spread: (x.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / x.len() as f64).sqrt(), all }
    }
}

/// Flat ground and marks on it.
fn plain(p: &Params) -> (Store, Marks) {
    let s = Store::new(Shape::new(Res::Mm1, [128, 128], 24, 8, None), 1.0);
    let m = Marks::new(&s.shape, p);
    (s, m)
}
fn ground(k: i32) -> Dab { Dab { cell: [k % 128, k / 128, 24], share: 1.0 } }
const LAY_TRAIL: [f32; LAID] = [0.275, 0.0, 0.0, 0.0, 0.0]; // 0.11 per mm2 at a share of 1

/// A trail of 0.11 per mm2 (one ant's) left alone until an exact one would be at a tenth of
/// `TRAIL_LOST`: for `DECAY_PASS` 1, 60 and 600 s, the seconds between passes that makes, what
/// there is, and what there should be.
fn decays(tau: f64) -> Vec<(f64, f64, f64)> {
    [1.0, 60.0, 600.0].into_iter().filter(|pass| *pass > 1.0 || tau < 1000.0).map(|pass| {
        let p = Params { trail_evap: tau, decay_pass: pass, field_eps: 0.0, ..Params::default() };
        let (s, mut m) = plain(&p);
        let all: Vec<Dab> = (0..4096).map(ground).collect();
        m.lay(&s, &all, &LAY_TRAIL, 5);
        let was = mean_of(&m, 4096);
        let every = m.pass(Mark::Trail);
        let pass = every as f64 * TICK;
        let passes = (tau * (0.11f64 / 0.000_32).ln() / pass) as u64;
        for k in 1..=passes { m.on(9, k * every); }
        (pass, mean_of(&m, 4096), was * (-(passes as f64) * pass / tau).exp())
    }).collect()
}
/// A mark laid at an even pace, a little every second: its mean over time, once it no longer
/// grows, over what it should be, and its highest over its lowest.
fn holds(tau: f64) -> (f64, f64) {
    let (s, mut m) = plain(&Params { trail_evap: tau, trail_max: 4000.0, ..Params::default() });
    let per_s = 0.01f32;
    let (mut sum, mut n, mut lo, mut hi) = (0.0, 0, f64::MAX, 0.0f64);
    // Ten decay times to get there, then whole passes for about two more.
    let pass = m.pass(Mark::Trail);
    let passes = |times: f64| (times * tau / TICK / pass as f64).ceil() as u64 * pass;
    let (from, to) = (passes(10.0), passes(10.0) + passes(2.0));
    for k in 0..to {
        if k % 60 == 0 { m.lay(&s, &[ground(700)], &[per_s * 2.5, 0.0, 0.0, 0.0, 0.0], k); }
        m.on(3, k + 1);
        if k >= from { let v = m.value(ground(700).cell, Mark::Trail) as f64 * STEP; sum += v; n += 1; lo = lo.min(v); hi = hi.max(v); }
    }
    (sum / n as f64 / (per_s as f64 * tau), hi / lo)
}
fn mean_of(m: &Marks, n: i32) -> f64 { (0..n).map(|k| m.value(ground(k).cell, Mark::Trail) as f64).sum::<f64>() * STEP / n as f64 }

/// The mean of the use mark, in steps, after one day in which each of many elements saw one
/// ant for one tick.
fn one_tick_of_use(n: u32) -> (f64, f64) {
    let p = Params { home_evap: 2820.0, ..Params::default() };
    let (s, mut m) = plain(&p);
    let day = (p.day_seconds / TICK).round();
    let (mut sum, mut all) = (0.0, 0.0);
    let mut seed = 0;
    while all < n as f64 {
        for k in 0..16384 { m.count(&s, [(k % 128) as f32 + 0.5, (k / 128) as f32 + 0.5, 24.0], [0.0, 0.0, 1.0], 1); }
        let before = m.tally[Mark::Use as usize].laid;
        m.on(seed, day as u64);
        sum += (m.tally[Mark::Use as usize].laid - before) as f64;
        all += 16384.0;
        seed += 1;
    }
    (sum / all, (1.0 - (-1.0 / p.use_tau).exp()) / day / STEP)
}
/// The mean, in steps, of deposits a hundredth of a step each.
fn small_deposits(n: u64) -> (f64, f64) {
    let (s, mut m) = plain(&Params::default());
    for k in 0..n { m.lay(&s, &[Dab { cell: [5, 5, 24], share: 1.0 }], &[2.5e-8, 0.0, 0.0, 0.0, 0.0], draw(3, k, 0, Stream::Lay, 0)); }
    (m.value([5, 5, 24], Mark::Trail) as f64 / n as f64, 0.01)
}
/// The use mark after many days in which one ant was there for this share of each.
fn use_of(share: f64, days: u64) -> (f64, u64) {
    let p = Params { home_evap: 2820.0, ..Params::default() };
    let (s, mut m) = plain(&p);
    let day = (p.day_seconds / TICK).round() as u64;
    for k in 1..=days { m.count(&s, [5.5, 5.5, 24.0], [0.0, 0.0, 1.0], (day as f64 * share) as u64); m.on(1, k * day); }
    (m.read([5.5, 5.5, 24.0], [0.0, 0.0, 1.0], Mark::Use) as f64, days)
}

#[derive(Debug)]
struct Trail { ends: f64, should_end: f64, empty_after: f64, bricks_left: usize, least_when_kept_up: f64, least_when_not: f64 }
/// A trail as one returning forager lays it far from the food (0.2 per mm, quality 1.4). When
/// does it fall below `TRAIL_LOST`? And with others coming after her at intervals 10% shorter
/// than that, and 10% longer: the least there is, over `TRAIL_LOST`.
fn trail(tau: f64) -> Trail {
    let p = Params { trail_evap: tau, ..Params::default() };
    let laid = p.trail_base * 1.4 / p.mark_strip_w;
    let should_end = tau * (laid / p.trail_lost).ln();
    let every = plain(&p).1.pass(Mark::Trail);
    let pass = every as f64 * TICK;
    let walked = |m: &mut Marks, s: &Store, k: u64| {
        let dabs: Vec<Dab> = (20..100).flat_map(|x| (62..65).map(move |y| Dab { cell: [x, y, 24], share: 1.0 })).collect();
        m.lay(s, &dabs, &[(p.trail_base * 1.4) as f32, 0.0, 0.0, 0.0, 0.0], k);
    };
    let read = |m: &Marks| (30..90).map(|x| m.read([x as f32, 63.5, 24.0], [0.0, 0.0, 1.0], Mark::Trail) as f64).sum::<f64>() / 60.0 / p.trail_lost;
    let (s, mut m) = plain(&p);
    walked(&mut m, &s, 0);
    let (mut ends, mut empty) = (f64::NAN, f64::NAN);
    let mut k = 0;
    while empty.is_nan() && (k as f64) < 100.0 * tau / pass + 100.0 {
        k += 1;
        m.on(2, k * every);
        if ends.is_nan() && read(&m) < 1.0 { ends = k as f64 * pass; }
        if m.of(Mark::Trail).next().is_none() { empty = k as f64 * pass; }
    }
    // The end of a day, when bricks are given back.
    m.on(2, (p.day_seconds / TICK).round() as u64 * 1000);
    let bricks_left = m.bricks();
    let least = |interval: f64| {
        let (s, mut m) = plain(&p);
        let (mut next, mut least) = (0.0, f64::MAX);
        for k in 0..(should_end * 12.0 / pass) as u64 {
            let now = k as f64 * pass;
            if k > 0 { m.on(4, k * every); }
            // What is there just before she comes.
            if k > 0 { least = f64::min(least, read(&m)); }
            if now >= next { walked(&mut m, &s, k); next += interval; }
        }
        least
    };
    Trail { ends, should_end, empty_after: empty, bricks_left, least_when_kept_up: least((should_end * 0.9 / pass).floor() * pass), least_when_not: least((should_end * 1.1 / pass).ceil() * pass) }
}

#[allow(dead_code)] // the gate prints `most`
#[derive(Debug)]
struct Home { per_mm: f64, rate: f64, most: f64, busiest: Vec<f64> }
/// Everyone walks on 44 mm2 of surface each. Nothing fades, so what an element gets per second,
/// times a decay time, is what it would come to hold. `per_mm`: all of it over what was laid
/// for each mm walked. `most`: the element that gets most, over
/// the mean. `busiest`: what the most marked 10%, 1% and 0.1% get at least, over the mean.
fn all_walk(res: Res, seconds: f64, seed: u64) -> Home {
    let program = AtRandom { stop: 0.0, leave: 1.0, dig: 0.0, drop: 0.0, hold: 0.0, touch: 0.0 };
    let mut w = small_world(res, 0, seed, 1);
    let p = Params { home_evap: 1e15, ..w.params };
    w.params = p;
    w.marks = Marks::new(&w.store.shape, &p);
    let room = 64.0 * 64.0;
    for k in 0..(room / 44.0) as u64 { let at = |n: u64| (4.0 + 56.0 * share(spread(seed, 2 * k + n))) as f32; w.add([at(0), at(1), 40.5]).unwrap(); }
    let mut walked = 0.0f64;
    let mut was: Vec<P> = w.ants().iter().map(|a| a.pose.middle.at).collect();
    w.run((seconds / TICK) as u64, 1, &program, |w| for (a, was) in w.ants().iter().zip(&mut was) {
        let d = sub(a.pose.middle.at, *was);
        walked += dot(d, d).sqrt() as f64;
        *was = a.pose.middle.at;
    });
    // On the ground, away from its edges, where strips are cut off.
    let mut all: Vec<f64> = (0..64 * 64).filter(|k| (4..60).contains(&(k % 64)) && (4..60).contains(&(k / 64))).map(|k| w.marks.value([k % 64, k / 64, 40], Mark::Home) as f64 * STEP / seconds).collect();
    all.sort_by(f64::total_cmp);
    let rate = all.iter().sum::<f64>() / all.len() as f64;
    let laid = w.marks.tally[Mark::Home as usize].laid as f64 * STEP;
    let most = w.marks.of(Mark::Home).map(|x| x.1).max().unwrap() as f64 * STEP / seconds;
    Home { per_mm: laid / walked / p.home_dep, rate, most: most / rate, busiest: [0.9, 0.99, 0.999].iter().map(|q| all[(all.len() as f64 * q) as usize] / rate).collect() }
}
