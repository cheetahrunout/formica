//! Rest is a drawn time, not a roll every tick (spec 19 step 6a).
use crate::draw::*;

/// Rates per motion-second of what can happen to an ant while she stays, by number.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rates { n: usize, of: [f64; 8] }
impl Rates {
    pub fn add(&mut self, rate: f64) {
        assert!(rate >= 0.0 && rate.is_finite(), "a rate of {rate}");
        self.of[self.n] = rate;
        self.n += 1;
    }
    pub fn total(&self) -> f64 { self.of[..self.n].iter().sum() }
    /// Ticks until the first of them happens, at least one: just what a chance of
    /// `1 - exp(-total * dt)` in every tick gives, since such a wait has no memory. None: never.
    pub fn wait(&self, dt: f64, x: u64) -> Option<u64> {
        let total = self.total();
        if total == 0.0 { return None; }
        // From (0, 1], whose logarithm is finite.
        let t = -libm::log(1.0 - share(x)) / (total * dt);
        Some(t.ceil().clamp(1.0, 1e15) as u64)
    }
    /// Which of them it is, in proportion to their rates.
    pub fn which(&self, x: u64) -> usize {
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
    #[test]
    fn waits_and_kinds_are_as_the_rates_say() {
        let (dt, n) = (1.0 / 60.0, 200_000u64);
        let r = of(&[0.05, 0.0, 0.15]);
        let x: Vec<u64> = (0..n).map(|i| r.wait(dt, draw(3, i, 1, Stream::Rest, 0)).unwrap()).collect();
        // In ticks, a chance of 1 - exp(-0.2 / 60) in each: mean 1 / p.
        let p = 1.0 - libm::exp(-0.2 * dt);
        assert!((x.iter().sum::<u64>() as f64 / n as f64 * p - 1.0).abs() < 0.01);
        assert!((x.iter().filter(|t| **t == 1).count() as f64 / n as f64 - p).abs() < 0.0006);
        let mut k = [0u32; 3];
        for i in 0..n { k[r.which(draw(3, i, 1, Stream::Event, 0))] += 1; }
        assert!(k[1] == 0 && (k[0] as f64 / n as f64 - 0.25).abs() < 0.005);
        assert_eq!(of(&[0.0]).wait(dt, 5), None);
        assert_eq!(of(&[1e9]).wait(dt, 5), Some(1));
    }
}
