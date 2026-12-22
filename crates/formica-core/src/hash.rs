//! One number for the whole state of a run (plan 3.7). Two runs that are the same have the
//! same, natively and in the browser, at any number of threads.

/// Every step can be undone, so a difference in one word cannot be lost by the words after it,
/// except by chance where two differences meet: 1 in 2^64.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hash(u64);
impl Hash {
    pub const NEW: Hash = Hash(0x243F_6A88_85A3_08D3);
    #[inline] pub fn add(&mut self, x: u64) {
        let h = (self.0 ^ x).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = h ^ h >> 32;
    }
    /// By its bits: -0 is not 0.
    #[inline] pub fn number(&mut self, x: f32) {
        debug_assert!(x.is_finite());
        self.add(x.to_bits() as u64);
    }
    pub fn value(self) -> u64 { self.0 }
}
