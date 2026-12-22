/// One staying ant after another, each until something happens to her: (ticks, what). Nestmates
/// come and go beside her and a larva in contact grows hungry, so her rates keep changing; and so
/// does the spoil she touches, of which she is not told. By
/// the drawn wait of spec 19 step 6a, and by a roll in every tick.
fn rests(n: u64, seed: u64) -> (Vec<(u64, usize)>, Vec<(u64, usize)>) { rests_of(n, seed, 1.0) }
fn rests_of(n: u64, seed: u64, faster: f64) -> (Vec<(u64, usize)>, Vec<(u64, usize)>) { (one_way(true, n, seed, faster), one_way(false, n, seed, faster)) }
/// Drawn, or rolled.
fn one_way(scheduled: bool, n: u64, seed: u64, faster: f64) -> Vec<(u64, usize)> {
    let longest = (Params::default().rest_redraw / TICK).round() as u64;
    let run = |who: u32| {
        // What is beside her, by draws of its own.
        let world = |k: u64, j: u32| draw(seed + scheduled as u64 * 1000, k, who, Stream::Wander, j);
        let roll = |k: u64, s: Stream, n: u32| draw(seed + scheduled as u64 * 1000, k, who, s, n);
        let mut mates = 0u32;
        let mut hungry = false;
        let mut pellets = 0u32;
        let picks = |pellets: u32| faster * 0.029 * pellets as f64;
        let rates = |mates: u32, hungry: bool, pellets: u32| {
            let mut r = Rates::default();
            r.add(faster * 0.2 / (1.0 + 0.8 * mates as f64)); // she leaves
            r.add(if hungry { faster * 0.1 } else { 0.0 }); // she feeds
            r.add(faster * 0.01 * mates as f64); // she is asked for food
            if scheduled { r.add_at_most(picks(26)); } else { r.add(picks(pellets)); } // she picks up
            r
        };
        // The tick of her next event, and whether she only draws again then.
        let mut next = (1, true);
        for k in 1u64.. {
            let r = rates(mates, hungry, pellets);
            if scheduled {
                if next.0 == k { match r.comes(TICK, !next.1, |s, n| roll(k, s, n), |_| picks(pellets)) {
                    Comes::Now(what) => return (k, what),
                    Comes::After(w) => next = (k + w.min(longest), w > longest),
                }}
            } else if share(roll(k, Stream::Chance, 0)) < 1.0 - libm::exp(-r.total() * TICK) {
                let mut left = share(roll(k, Stream::Event, 0)) * r.total();
                let each = [faster * 0.2 / (1.0 + 0.8 * mates as f64), if hungry { faster * 0.1 } else { 0.0 }, faster * 0.01 * mates as f64];
                return (k, each.iter().position(|x| { left -= x; left < 0.0 }).unwrap_or(3));
            }
            let was = (mates, hungry);
            if share(world(k, 0)) < 0.01 { mates += 1; }
            if mates > 0 && share(world(k, 1)) < 0.004 * mates as f64 { mates -= 1; }
            if share(world(k, 2)) < 0.005 { hungry = !hungry; }
            // Mostly none, now and then some.
            if share(world(k, 3)) < 0.01 { pellets = (share(world(k, 4)) * 60.0 - 33.0).max(0.0) as u32; }
            if scheduled && was != (mates, hungry) { next = (k + 1, true); }
        }
        unreachable!()
    };
    (0..n).map(|w| run(w as u32)).collect()
}
/// Chance of two samples as different as these from one source: of the times by Kolmogorov and
/// Smirnov's test, of the four kinds by chi-square.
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
    let chi: f64 = (0..4).map(|k| { let both = count(a, k) + count(b, k); [a, b].iter().map(|s| { let want = both * s.len() as f64 / whole; (count(s, k) - want).powi(2) / want }).sum::<f64>() }).sum();
    // Three degrees of freedom.
    (p.clamp(0.0, 1.0), libm::erfc((chi / 2.0).sqrt()) + (2.0 * chi / std::f64::consts::PI).sqrt() * (-chi / 2.0).exp())
}
