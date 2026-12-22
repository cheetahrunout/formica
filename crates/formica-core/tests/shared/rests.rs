/// One staying ant after another, each until something happens to her: (ticks, what). Nestmates
/// come and go beside her and a larva in contact grows hungry, so her rates keep changing. By
/// the drawn wait of spec 19 step 6a, and by a roll in every tick.
fn rests(n: u64, seed: u64) -> (Vec<(u64, usize)>, Vec<(u64, usize)>) { rests_of(n, seed, 1.0) }
fn rests_of(n: u64, seed: u64, faster: f64) -> (Vec<(u64, usize)>, Vec<(u64, usize)>) {
    let longest = (Params::default().rest_redraw / TICK).round() as u64;
    let run = |scheduled: bool, who: u32| {
        // What is beside her, by draws of its own.
        let world = |k: u64, j: u32| draw(seed + scheduled as u64 * 1000, k, who, Stream::Wander, j);
        let roll = |k: u64, s: Stream| draw(seed + scheduled as u64 * 1000, k, who, s, 0);
        let mut mates = 0u32;
        let mut hungry = false;
        let rates = |mates: u32, hungry: bool| {
            let mut r = Rates::default();
            r.add(faster * 0.2 / (1.0 + 0.8 * mates as f64)); // she leaves
            r.add(if hungry { faster * 0.1 } else { 0.0 }); // she feeds
            r.add(faster * 0.01 * mates as f64); // she is asked for food
            r
        };
        let wait = |now: u64, r: &Rates| { let w = r.wait(TICK, roll(now, Stream::Rest)); (now + w.unwrap_or(longest).min(longest), w.is_none_or(|w| w > longest)) };
        let mut next = wait(0, &rates(0, false));
        for k in 1u64.. {
            let r = rates(mates, hungry);
            if scheduled {
                if next.0 == k && !next.1 { return (k, r.which(roll(k, Stream::Event))); }
                if next.0 == k { next = wait(k, &r); }
            } else if share(roll(k, Stream::Chance)) < 1.0 - libm::exp(-r.total() * TICK) {
                return (k, r.which(roll(k, Stream::Event)));
            }
            let was = (mates, hungry);
            if share(world(k, 0)) < 0.01 { mates += 1; }
            if mates > 0 && share(world(k, 1)) < 0.004 * mates as f64 { mates -= 1; }
            if share(world(k, 2)) < 0.005 { hungry = !hungry; }
            if scheduled && was != (mates, hungry) { next = wait(k, &rates(mates, hungry)); }
        }
        unreachable!()
    };
    ((0..n).map(|w| run(true, w as u32)).collect(), (0..n).map(|w| run(false, w as u32)).collect())
}
/// Chance of two samples as different as these from one source: of the times by Kolmogorov and
/// Smirnov's test, of the three kinds by chi-square.
fn compare(a: &[(u64, usize)], b: &[(u64, usize)]) -> (f64, f64) {
    let times = |x: &[(u64, usize)]| { let mut t: Vec<u64> = x.iter().map(|x| x.0).collect(); t.sort_unstable(); t };
    let (x, y) = (times(a), times(b));
    let (mut i, mut j, mut most) = (0, 0, 0.0f64);
    while i < x.len() && j < y.len() {
        let t = x[i].min(y[j]);
        while i < x.len() && x[i] == t { i += 1; }
        while j < y.len() && y[j] == t { j += 1; }
        most = most.max((i as f64 / x.len() as f64 - j as f64 / y.len() as f64).abs());
    }
    let l = most * (x.len() as f64 * y.len() as f64 / (x.len() + y.len()) as f64).sqrt();
    let p: f64 = if l < 0.2 { 1.0 } else { 2.0 * (1..100).map(|k| (if k % 2 == 1 { 1.0 } else { -1.0 }) * (-2.0 * (k as f64 * l).powi(2)).exp()).sum::<f64>() };
    let count = |x: &[(u64, usize)], k: usize| x.iter().filter(|x| x.1 == k).count() as f64;
    let whole = (a.len() + b.len()) as f64;
    let chi: f64 = (0..3).map(|k| { let both = count(a, k) + count(b, k); [a, b].iter().map(|s| { let want = both * s.len() as f64 / whole; (count(s, k) - want).powi(2) / want }).sum::<f64>() }).sum();
    // Two degrees of freedom.
    (p.clamp(0.0, 1.0), (-chi / 2.0).exp())
}
