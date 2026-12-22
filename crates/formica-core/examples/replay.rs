//! A run of the random world as a list of state hashes, for `tools/check_wasm.sh`.
//! `replay VOXELS_PER_MM ANTS SEED TICKS EVERY THREADS`; what happened goes to stderr.
use formica_core::{random::*, units::Res};
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().expect("whole numbers")).collect();
    let [per_mm, ants, seed, ticks, every, threads] = a[..] else { panic!("six numbers: voxels per mm, ants, seed, ticks, every, threads") };
    let res = Res::ALL.into_iter().find(|r| r.per_mm() as u64 == per_mm).expect("1, 2 or 4 voxels to the mm");
    let t = std::time::Instant::now();
    let mut w = small_world(res, ants as u32, seed, threads as usize);
    let (mut out, mut rested) = (format!("{} {:016x}\n", w.tick, w.hash()), 0);
    w.run(ticks, threads as usize, &AtRandom::default(), |w| {
        rested += w.resting() as u64;
        if w.tick % every == 0 { out += &format!("{} {:016x}\n", w.tick, w.hash()); }
    });
    print!("{out}");
    if let Err(e) = w.check() { panic!("{e}"); }
    eprintln!("{} ants, {:.0}% at rest, {} threads: {:.1} s; {:?}", w.ants().len(), 100.0 * rested as f64 / (ticks * w.ants().len() as u64) as f64, threads, t.elapsed().as_secs_f64(), w.seen);
}
