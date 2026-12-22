//! Gate 4.1 (docs/FORMICA2-PLAN.md section 7): marks on surfaces and their decay, and what they
//! cost. `cargo run --release -p formica-core --example gates_marks`
use formica_core::{draw::*, field::*, marks::*, nest, params::*, random::*, rest::Rates, senses::*, store::*, units::*, vec::*, world::*};
use std::time::Instant;
include!("../tests/shared/marks.rs");

fn main() {
    println!("A. What is read along the middle of a strip, over what was laid (0.082 per mm over 2.5 mm): mean of 12\n   headings, the lowest and highest of them, and the largest spread along one strip. On level ground also\n   all there is over all that was laid.");
    println!("   elements   slope      1 mm voxels                0.5 mm                     0.25 mm");
    for field_res in [2.0, 1.0, 0.5] { for slope in [0.0, 30.0, 45.0, 60.0] {
        print!("   {field_res:<8} {slope:>4} deg");
        for res in Res::ALL {
            if field_res < res.mm() { print!("   -                       "); continue; }
            let r = ramp(res, field_res, slope);
            let x: Vec<Read> = (0..12).map(|k| r.density(k as f64 * 0.55 + 0.1, 0.3667)).collect();
            let m = x.iter().map(|x| x.mean);
            print!("   {:.3} ({:.3}-{:.3}) {:.3}", m.clone().sum::<f64>() / 12.0, m.clone().fold(f64::MAX, f64::min), m.fold(0.0, f64::max), x.iter().map(|x| x.spread).fold(0.0, f64::max));
            if slope == 0.0 && res == Res::Quarter { print!("   all {:.4}", x.iter().map(|x| x.all).sum::<f64>() / 12.0); }
        }
        println!();
    }}
    println!("\nB. A mark nobody renews, when an exact one is at a tenth of TRAIL_LOST; and one laid at an even pace.");
    println!("   decay time   s between passes: mark over exact                     laid evenly: mean over exact, highest over lowest");
    for tau in [37.0, 98.0, 2820.0, 28200.0] {
        print!("   {tau:>8}  ");
        let x: Vec<String> = decays(tau).iter().map(|(pass, got, exact)| format!("{pass:.2}: {:.4}", got / exact)).collect();
        print!("  {:<56}", x.join("   "));
        if tau < 5000.0 { let (mean, wave) = holds(tau); println!("{mean:.4}   {wave:.3}"); } else { println!("-"); }
    }
    println!("\nC. A trail as one returning forager lays it far from the food. What is there just before the next one comes,\n   over TRAIL_LOST, if she comes 10% sooner than it would end, and 10% later.");
    for tau in [98.0, 2820.0] { let t = trail(tau); println!("   decay time {tau}: ends after {:.0} s, exactly {:.0}; nothing left after {:.0} s, in {} bricks; sooner {:.2}, later {:.2}", t.ends, t.should_end, t.empty_after, t.bricks_left, t.least_when_kept_up, t.least_when_not); }
    println!("\nD. Every tick is kept. One ant for one tick: {:.4} steps of the use mark, should be {:.4}.", one_tick_of_use(2_000_000).0, one_tick_of_use(1).1);
    println!("   Deposits of a hundredth of a step: {:.5}. An ant who is always there: {:.4} per mm2; a quarter of the time: {:.4}.", small_deposits(1_000_000).0, use_of(1.0, 120).0, use_of(0.25, 120).0);
    println!("\nE. Everyone walks, on 44 mm2 each. What the ground gets per second, and at a decay time of 28,200 s, against HOME_MAX 2,000.");
    for res in Res::ALL {
        let h = all_walk(res, 900.0, 7);
        println!("   {res:?}: laid per mm walked, over HOME_DEP: {:.3}. Per s {:.4} per mm2; top 10%, 1%, 0.1%: {:.2}, {:.2}, {:.2} times the mean; the most {:.2}, or {:.0} per mm2", h.per_mm, h.rate, h.busiest[0], h.busiest[1], h.busiest[2], h.most, h.most * h.rate * 28_200.0);
    }
    println!("\nF. Cost of one walking ant for one tick, 5,000 ants, one thread, 0.5 mm, best of 12, contact left out:");
    for (name, lays) in [("laying nothing", false), ("home mark, and trail if she carries", true)] {
        let mut w = small_world(Res::Half, 5000, 1, 4);
        // So many in this small world would touch hundreds each.
        w.params.contact_gap = -10.0;
        let q = Lays(AtRandom { stop: 0.0, leave: 1.0, dig: 0.0, drop: 0.0, hold: 0.0, touch: 0.0 }, lays);
        w.run(60, 1, &q, |_| {});
        let best = (0..12).map(|_| { let t = Instant::now(); w.run(60, 1, &q, |_| {}); t.elapsed().as_secs_f64() }).fold(f64::MAX, f64::min);
        println!("   {name:<38} {:.0} ns", best * 1e9 / 60.0 / w.ants().len() as f64);
        if !lays { continue; }
        let mut sum = 0.0;
        let best = (0..40).map(|_| { let t = Instant::now(); for a in w.ants() { sum += w.marks.read(madd(a.pose.middle.at, a.pose.middle.up, -0.47), a.pose.middle.up, Mark::Home); } t.elapsed().as_secs_f64() }).fold(f64::MAX, f64::min);
        println!("   one reading of one mark                {:.0} ns{}", best * 1e9 / w.ants().len() as f64, if sum < 0.0 { "!" } else { "" });
    }
    println!("\nG. A nest of 5,000 ants' size with four marks on every surface of it:");
    let p = Params { home_evap: 2820.0, forager_mark_tau: 2820.0, junction_max: 10.0, junction_mark_tau: 2820.0, ..Params::default() };
    let mut s = Store::new(Shape::standard(Res::Half), 1.0);
    nest::Nest::new(5000, 1).build(&mut s);
    let mut m = Marks::new(&s.shape, &p);
    let mut n = 0u64;
    let bricks: Vec<Vox> = s.changed_bricks().collect();
    for b in bricks { for k in 0..64 { let d = Dab { cell: [b[0] * 4 + (k & 3), b[1] * 4 + (k >> 2 & 3), b[2] * 4 + (k >> 4)], share: 1.0 }; m.lay(&s, &[d], &[0.1, 0.1, 0.1, 0.1, 0.0], k as u64); } }
    for _ in m.of(Mark::Home) { n += 1; }
    let t = Instant::now();
    m.on(1, m.pass(Mark::Home));
    println!("   {n} elements in {} bricks, {:.1} MB; one decay pass of all four {:.1} ms", m.bricks(), m.bytes() as f64 / 1e6, t.elapsed().as_secs_f64() * 1e3);
}
struct Lays(AtRandom, bool);
impl Program for Lays {
    fn walks(&self, me: &Ant, s: &Senses, p: &Params, c: &Chance) -> Wish { let mut w = self.0.walks(me, s, p, c); if !self.1 { w.lay = [0.0; LAID]; } w }
    fn rates(&self, me: &Ant, s: &Senses, p: &Params) -> Rates { self.0.rates(me, s, p) }
    fn happens(&self, me: &Ant, k: usize) -> Wish { self.0.happens(me, k) }
}
