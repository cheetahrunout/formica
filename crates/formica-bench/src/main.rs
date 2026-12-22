//! `cargo run --release -p formica-bench`: what an ant costs per tick on this machine.
//! See crates/formica-bench/README.md.
mod contact;
mod field;
mod kit;
mod lanes;
mod nest;
mod real;
use contact::*;
use field::Field;
use kit::*;
use nest::Nest;
use real::*;
use std::{io::Write, sync::Arc, sync::Barrier, time::Instant};

#[derive(Clone, Copy)]
struct Case { how: u8, search: u8, parts: u8, pack: usize }
const OLD: u8 = 9; // the study's ant
const STUDY: Case = Case { how: OLD, search: LIST, parts: ALL, pack: 0 };
const SPEC: Case = Case { how: LANES, search: RUNS, parts: ALL, pack: 100 };

/// Which loops a float type has: the lanes are 32 bits only.
trait Loops: Real { fn lanes(w: &mut World<Self>, parts: u8); }
impl Loops for f32 { fn lanes(w: &mut World<f32>, parts: u8) { w.lanes(parts) } }
impl Loops for f64 { fn lanes(_: &mut World<f64>, _: u8) { unreachable!() } }

struct Seen { ns: f64, samples: f64, touching: f64, blocked: f64, off: f64 }

/// `tries` times the same `ticks`, each from the same warmed-up colony.
fn go<T: Loops>(nest: &Nest, field: &Arc<Field>, ants: usize, ticks: usize, tries: usize, c: Case, start: &Barrier) -> Vec<Seen> {
    let mut w = World::<T>::new(nest, field.clone(), ants, if c.how == OLD { 4.0 } else { 5.0 });
    let step = |w: &mut World<T>| match (c.how, c.search) {
        (OLD, LIST) => w.study::<LIST>(c.parts),
        (OLD, CELLS) => w.study::<CELLS>(c.parts),
        (OLD, _) => w.study::<RUNS>(c.parts),
        (LANES, _) => T::lanes(w, c.parts),
        (PLAIN, _) => w.spec::<PLAIN>(c.parts),
        _ => w.spec::<AS_TESTED>(c.parts),
    };
    for _ in 0..30 { if c.how == OLD { w.study::<RUNS>(ALL) } else { w.spec::<PLAIN>(ALL) } }
    let warm = w;
    start.wait();
    (0..tries).map(|_| {
        let mut w = warm.clone();
        (w.samples, w.touching, w.blocked, w.off) = (0, 0, 0, 0);
        let mut s = 0.0;
        for k in 0..ticks {
            let t = Instant::now();
            if c.pack > 0 && k % c.pack == 0 { w.pack(); }
            step(&mut w);
            s += t.elapsed().as_secs_f64();
        }
        w.count_off();
        let n = (ants * ticks) as f64;
        Seen { ns: s * 1e9 / n, samples: w.samples as f64 / n, touching: w.touching as f64 / n, blocked: w.blocked as f64 / n, off: w.off as f64 / ants as f64 }
    }).collect()
}

struct Bench { out: Vec<Box<dyn Write>>, ticks: usize, again: usize }
impl Bench {
    fn say(&mut self, s: &str) { for o in &mut self.out { writeln!(o, "{s}").unwrap(); } }
    /// The fastest of `again` tries: on a shared machine, the one least disturbed.
    fn row<T: Loops>(&mut self, name: &str, nest: &Nest, field: &Arc<Field>, ants: usize, c: Case) -> f64 {
        let ticks = self.ticks * 5000 / ants / if c.how == AS_TESTED { 8 } else { 1 };
        let one = Barrier::new(1);
        let mut all = go::<T>(nest, field, ants, ticks, self.again, c, &one);
        all.sort_by(|a, b| a.ns.total_cmp(&b.ns));
        let s = &all[0];
        self.say(&format!("{name:<52}{:>8.0}{:>9.0}{:>9.2}{:>9.1}{:>9.2}{:>8.2}%{:>7.1}%", s.ns, all[all.len() / 2].ns, 1e3 / s.ns, s.samples, s.touching, 100.0 * s.blocked, 100.0 * s.off));
        s.ns
    }
    fn head(&mut self, what: &str) {
        self.say(&format!("\n{what}\n{:<52}{:>8}{:>9}{:>9}{:>9}{:>9}{:>9}{:>8}", "", "ns", "median", "M/s", "samples", "touching", "blocked", "off"));
    }
}

fn dump(path: &str, nest: &Nest, field: &Arc<Field>, ants: usize) {
    let w = World::<f64>::new(nest, field.clone(), ants, 4.0);
    let mut o = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let h = [field.n[0], field.n[1], field.n[2], field.top.len(), field.node.len(), field.pool.len(), ants];
    let mut words: Vec<u32> = h.iter().map(|&x| x as u32).chain(field.top.iter().copied()).chain(field.node.iter().copied()).collect();
    if words.len() % 2 == 1 { words.push(0); }
    for x in words { o.write_all(&x.to_le_bytes()).unwrap(); }
    for i in 0..ants { for x in w.pos[i].iter().chain(&w.dir[i]) { o.write_all(&x.to_le_bytes()).unwrap(); } }
    o.write_all(&field.pool.iter().map(|&x| x as u8).collect::<Vec<u8>>()).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let threads: usize = opt("--threads").map_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()), |x| x.parse().unwrap());
    let quick = args.iter().any(|a| a == "--quick");
    let mut b = Bench { out: vec![Box::new(std::io::stdout())], ticks: 30, again: if quick { 1 } else { 3 } };
    if let Some(f) = opt("--out") { b.out.push(Box::new(std::fs::File::create(f).unwrap())); }
    b.say(&format!("formica-bench, {} {}, {threads} threads, bounds checks {}", std::env::consts::OS, std::env::consts::ARCH, if cfg!(feature = "checked") { "on" } else { "off" }));
    b.say("ns: per ant-tick, one thread, the fastest try, then the median. M/s: million ant-ticks per second.");
    b.say("samples: reads of the distance field. off: ants more than 0.1 mm from standing height.");

    // Only what gate 2.4 is measured against (step 5.5).
    if args.iter().any(|a| a == "--kit") {
        for (n, res) in [(5000, 0.5), (5000, 0.25), (1320, 0.5), (1320, 0.25)] {
            let nest = Nest::new(n, 1);
            let f = Arc::new(Field::new(&nest, res));
            for (name, parts) in [("body", 0), ("body and contact", CONTACT), ("body and antennae", ANTENNAE)] { b.row::<f32>(&format!("{n} ants, {res} mm: {name}"), &nest, &f, n, Case { parts, ..SPEC }); }
            b.row::<f32>(&format!("{n} ants, {res} mm: the kit"), &nest, &f, n, SPEC);
        }
        return;
    }
    // Only the study's loop in Node at 0.5 mm, whose time on the workstation is known (step 5.7).
    if args.iter().any(|a| a == "--node") {
        let big = Nest::new(5000, 1);
        let field = [Arc::new(Field::new(&big, 0.5))];
        return in_node(&mut b, &big, &field);
    }
    let big = Nest::new(5000, 1);
    let fields: Vec<Arc<Field>> = [1.0, 0.5, 0.25].iter().map(|&r| Arc::new(Field::new(&big, r))).collect();
    for f in &fields {
        b.say(&format!("nest at {:>4} mm: {} shapes, {:.1} m of tunnel, {:.0} cm3 of void, {} bricks, {:.1} MB of field", f.res, big.shapes.len(), big.tunnel_mm / 1000.0, f.void_cm3(), f.pool.len() / 512, (f.pool.len() + 4 * f.node.len() + 4 * f.top.len()) as f64 / 1e6));
    }

    for f in &fields[1..] {
        b.head(&format!("The study's ant, 5,000 of them, {} mm", f.res));
        b.row::<f64>("as the review timed it", &big, f, 5000, STUDY);
        b.row::<f32>("  in 32-bit floats", &big, f, 5000, STUDY);
        b.row::<f32>("  + contact by packed cells", &big, f, 5000, Case { search: CELLS, ..STUDY });
        b.row::<f32>("  + contact by runs of cells", &big, f, 5000, Case { search: RUNS, ..STUDY });
        b.row::<f32>("  + ants packed by place every 100 ticks", &big, f, 5000, Case { search: RUNS, pack: 100, ..STUDY });
        b.row::<f64>("  the same in 64 bits", &big, f, 5000, Case { search: RUNS, pack: 100, ..STUDY });
        b.row::<f32>("  geometry only", &big, f, 5000, Case { search: RUNS, pack: 100, parts: 0, ..STUDY });
    }
    for f in &fields {
        b.head(&format!("The ant of spec 16, 5,000 of them, {} mm", f.res));
        b.row::<f32>("every walk as the prototype made it", &big, f, 5000, Case { how: AS_TESTED, ..SPEC });
        b.row::<f32>("her own step careful, the other walks cheap", &big, f, 5000, Case { how: PLAIN, ..SPEC });
        b.row::<f32>("  the same, four walks at a time", &big, f, 5000, SPEC);
        b.row::<f32>("    of that, body only", &big, f, 5000, Case { parts: 0, ..SPEC });
        b.row::<f32>("    body and antennae", &big, f, 5000, Case { parts: ANTENNAE, ..SPEC });
        b.row::<f32>("    body and contact", &big, f, 5000, Case { parts: CONTACT, ..SPEC });
    }
    b.head("The ant of spec 16 in smaller colonies");
    for (n, res) in [(2600, 0.5), (1320, 0.5), (544, 0.5), (150, 0.5), (1320, 1.0), (1320, 0.25)] {
        let nest = Nest::new(n, 1);
        let f = Arc::new(Field::new(&nest, res));
        b.row::<f32>(&format!("{n} ants, {:.0} cm3, {res} mm", f.void_cm3()), &nest, &f, n, SPEC);
    }

    b.say(&format!("\nRuns side by side, the ant of spec 16, million ant-ticks per second of the whole machine\n{:<30}{:>8}{:>8}{:>12}", "", "runs", "M/s", "over one"));
    for (n, res) in [(5000, 0.5), (1320, 0.5), (1320, 0.25), (1320, 1.0)] {
        let nest = Nest::new(n, 1);
        // Every run has a nest of its own, as separate colonies would.
        let mut one = 0.0;
        for runs in [1, threads] {
            let ticks = 3 * b.ticks * 5000 / n;
            let start = Barrier::new(runs);
            let sum: f64 = std::thread::scope(|s| {
                let t: Vec<_> = (0..runs).map(|_| s.spawn(|| { let f = Arc::new(Field::new(&nest, res)); go::<f32>(&nest, &f, n, ticks, 1, SPEC, &start)[0].ns })).collect();
                t.into_iter().map(|x| 1e3 / x.join().unwrap()).sum()
            });
            if runs == 1 { one = sum; }
            b.say(&format!("{:<30}{runs:>8}{sum:>8.2}{:>12.1}", format!("{n} ants, {res} mm"), sum / one));
        }
    }

    if !args.iter().any(|a| a == "--no-node") { in_node(&mut b, &big, &fields[1..]); }
}
fn in_node(b: &mut Bench, big: &Nest, fields: &[Arc<Field>]) {
    b.say("\nThe same loop as the study's, in Node (its text says which)");
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/node/loop.mjs");
    for f in fields {
        let path = std::env::temp_dir().join(format!("formica-bench-{}.bin", f.res));
        dump(path.to_str().unwrap(), big, f, 5000);
        for _ in 0..b.again.min(3) {
            match std::process::Command::new("node").arg(script).arg(&path).arg(f.res.to_string()).arg(b.ticks.to_string()).output() {
                Ok(o) if o.status.success() => { let s = String::from_utf8_lossy(&o.stdout).trim().to_string(); b.say(&s) }
                Ok(o) => { let s = String::from_utf8_lossy(&o.stderr).to_string(); b.say(&format!("node failed: {s}")) }
                Err(e) => b.say(&format!("node not run: {e}")),
            }
        }
        std::fs::remove_file(path).ok();
    }
}
