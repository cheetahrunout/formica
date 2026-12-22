//! Rest is a drawn time, not a roll every tick (spec 19 step 6a).
use crate::draw::*;

/// Rates per motion-second of what can happen to an ant while she stays, by number.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rates { n: usize, of: [f64; 8], most: [bool; 8] }
/// What comes next: nothing for so many ticks, or this in the present one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Comes { After(u64), Now(usize) }
impl Rates {
    pub fn add(&mut self, rate: f64) {
        assert!(rate >= 0.0 && rate.is_finite(), "a rate of {rate}");
        self.of[self.n] = rate;
        self.n += 1;
    }
    /// A rate that takes work to find, or that changes with nothing to tell her: the most it can
    /// be. What it is is asked when it might happen, so she need not draw again when it changes.
    pub fn add_at_most(&mut self, rate: f64) { self.most[self.n] = true; self.add(rate); }
    pub fn total(&self) -> f64 { self.of[..self.n].iter().sum() }

    /// From the start of a tick; or, if she drew before that something was to come in this one,
    /// from there (`in_this`). It is just what a chance of `1 - exp(-total * dt)` in every tick
    /// gives, since such a wait has no memory. Of those added at most, `is` tells what they are:
    /// what might have happened does in that proportion, and otherwise she waits on from that
    /// moment, which may be within the same tick (thinning: Lewis & Shedler 1979).
    pub fn comes(&self, dt: f64, in_this: bool, draw: impl Fn(Stream, u32) -> u64, mut is: impl FnMut(usize) -> f64) -> Comes {
        let total = self.total() * dt;
        if total == 0.0 { return Comes::After(u64::MAX); }
        // From (0, 1], whose logarithm is finite.
        let wait = |n: u32, most: f64| -libm::log(1.0 - most * share(draw(Stream::Rest, n))) / total;
        let mut at = wait(0, if in_this { 1.0 - libm::exp(-total) } else { 1.0 });
        for n in 0.. {
            if at >= 1.0 { return Comes::After(at as u64); }
            let which = self.which(draw(Stream::Event, 2 * n));
            if !self.most[which] { return Comes::Now(which); }
            let (most, now) = (self.of[which], is(which));
            assert!(now <= most, "a rate of {now}, and at most {most}");
            if share(draw(Stream::Event, 2 * n + 1)) * most < now { return Comes::Now(which); }
            at += wait(n + 1, 1.0);
        }
        unreachable!()
    }
    /// Which of them it is, in proportion to their rates.
    fn which(&self, x: u64) -> usize {
        let mut left = share(x) * self.total();
        for (k, r) in self.of[..self.n].iter().enumerate() { if left < *r { return k; } left -= r; }
        // By rounding only: the last that can happen at all.
        self.of[..self.n].iter().rposition(|r| *r > 0.0).expect("something can happen")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn of(r: &[f64]) -> Rates { let mut x = Rates::default(); r.iter().for_each(|r| x.add(*r)); x }
    /// In ticks that she rested, and what it was then.
    fn rest(r: &Rates, dt: f64, who: u32, is: f64) -> (u64, usize) {
        let (mut k, mut in_this) = (0, false);
        loop { match r.comes(dt, in_this, |s, n| draw(3, k, who, s, n), |_| is) { Comes::Now(w) => return (k, w), Comes::After(n) => { k += n; in_this = true; } } }
    }
    #[test]
    fn waits_and_kinds_are_as_the_rates_say() {
        // The second time with a third of them that turn out to be a tenth of what they could
        // be. In ticks so long that several often come in one.
        let mut most = of(&[0.05, 0.0]);
        most.add_at_most(1.5);
        for (r, is) in [(of(&[0.05, 0.0, 0.15]), 0.0), (most, 0.15)] { for dt in [1.0 / 60.0, 2.0] {
            let n = 200_000;
            let x: Vec<(u64, usize)> = (0..n).map(|i| rest(&r, dt, i, is)).collect();
            // A chance of 1 - exp(-0.2 dt) in each tick: the mean number that pass before is (1 - p) / p.
            let p = 1.0 - libm::exp(-0.2 * dt);
            let mean = x.iter().map(|x| x.0).sum::<u64>() as f64 / n as f64;
            assert!((mean / ((1.0 - p) / p) - 1.0).abs() < 0.01, "{mean}");
            assert!((x.iter().filter(|x| x.0 == 0).count() as f64 / n as f64 - p).abs() < 3.5 * (p / n as f64).sqrt());
            let kind = |k| x.iter().filter(|x| x.1 == k).count() as f64 / n as f64;
            assert!(kind(1) == 0.0 && (kind(0) - 0.25).abs() < 0.005, "{}", kind(0));
        }}
        assert_eq!(of(&[0.0]).comes(1.0, false, |_, _| 5, |_| 0.0), Comes::After(u64::MAX));
        assert_eq!(of(&[1e9]).comes(1.0, false, |_, _| 5, |_| 0.0), Comes::Now(0));
    }
}
