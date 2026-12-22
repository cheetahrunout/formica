//! Random numbers that depend on what they are for and not on when they were asked
//! (plan 3.7): Philox 4x32-10 (Salmon et al. 2011, "Parallel random numbers: as easy as
//! 1, 2, 3"), keyed by seed, tick, who, which stream and how many before.

/// What a draw is for. Two streams never share a number.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u16)]
pub enum Stream {
    /// Ties between places equally near an edit's point.
    EditTie = 1,
    /// The heading's own noise (spec 16 step 15).
    Wander = 2,
    /// Which way she turns when blocked (spec 16 step 7).
    Blocked = 3,
    /// How long until something happens to a staying ant (spec 19 step 6a).
    Rest = 4,
    /// What it is.
    Event = 5,
    /// Whether something with a rate happens to a walking ant in this tick.
    Chance = 6,
    /// Rounding what she lays (spec 04 step 1a).
    Lay = 7,
    /// Rounding what decay leaves of a mark; `who` is a brick of the marks.
    Decay = 8,
    /// Whose turn it is when several act in one tick.
    Turn = 9,
    /// Ties between places as low as each other, where spoil could slide; for nobody (0).
    Settle = 10,
}

#[inline]
fn philox(mut c: [u32; 4], mut k: [u32; 2]) -> [u32; 4] {
    for _ in 0..10 {
        let a = 0xD251_1F53u64 * c[0] as u64;
        let b = 0xCD9E_8D57u64 * c[2] as u64;
        c = [(b >> 32) as u32 ^ c[1] ^ k[0], b as u32, (a >> 32) as u32 ^ c[3] ^ k[1], a as u32];
        k = [k[0].wrapping_add(0x9E37_79B9), k[1].wrapping_add(0xBB67_AE85)];
    }
    c
}

/// 64 random bits. `tick` stays below 2^48, which is 170,000 years of 1/60 s.
#[inline]
pub fn draw(seed: u64, tick: u64, who: u32, stream: Stream, n: u32) -> u64 {
    debug_assert!(tick >> 48 == 0);
    let c = philox([tick as u32, (tick >> 32) as u32 | (stream as u32) << 16, who, n], [seed as u32, (seed >> 32) as u32]);
    c[0] as u64 | (c[1] as u64) << 32
}

/// A number in [0, 1), with 53 random bits.
#[inline] pub fn share(x: u64) -> f64 { (x >> 11) as f64 / (1u64 << 53) as f64 }
/// A normally distributed number of mean 0 and spread 1 (Box & Muller 1958), from one draw.
#[inline]
pub fn normal(x: u64) -> f64 {
    let (a, b) = ((x >> 32) as f64 + 0.5, (x as u32) as f64);
    const ALL: f64 = (1u64 << 32) as f64;
    (-2.0 * libm::log(a / ALL)).sqrt() * libm::cos(std::f64::consts::TAU * b / ALL)
}

/// Spreads one draw over many things, such as the voxels of one edit.
#[inline]
pub fn spread(key: u64, i: u64) -> u64 {
    let mut z = key ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The authors' own test vectors (Random123, `kat_vectors`, philox4x32 10).
    #[test]
    fn known_answers() {
        assert_eq!(philox([0; 4], [0; 2]), [0x6627e8d5, 0xe169c58d, 0xbc57ac4c, 0x9b00dbd8]);
        assert_eq!(philox([u32::MAX; 4], [u32::MAX; 2]), [0x408f276d, 0x41c83b0e, 0xa20bc7c6, 0x6d5451fd]);
        assert_eq!(philox([0x243f6a88, 0x85a308d3, 0x13198a2e, 0x03707344], [0xa4093822, 0x299f31d0]), [0xd16cfe09, 0x94fdcceb, 0x5001e420, 0x24126ea1]);
    }
    #[test]
    fn normal_numbers_are_normal() {
        let n = 200_000;
        let x: Vec<f64> = (0..n).map(|i| normal(draw(7, i, 3, Stream::Wander, 0))).collect();
        let mean = |f: &dyn Fn(f64) -> f64| x.iter().map(|x| f(*x)).sum::<f64>() / n as f64;
        assert!(mean(&|x| x).abs() < 0.01 && (mean(&|x| x * x) - 1.0).abs() < 0.02 && (mean(&|x| x.powi(4)) - 3.0).abs() < 0.1);
        assert!((mean(&|x| (x.abs() < 1.0) as u8 as f64) - 0.6827).abs() < 0.005);
    }
}
