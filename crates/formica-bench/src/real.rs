//! One float type for the whole loop, 32 or 64 bits, chosen at compile time, and the
//! little vector the loop needs.
use std::ops::{Add, Div, Mul, Neg, Sub};

pub trait Real:
    Copy + PartialOrd + Send + Sync + 'static
    + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Neg<Output = Self>
{
    fn of(x: f64) -> Self;
    fn f64(self) -> f64;
    fn root(self) -> Self;
    /// Towards zero. Positions are never negative.
    fn whole(self) -> usize;
    fn from_whole(x: usize) -> Self;
    fn from_i8(x: i8) -> Self;
}
macro_rules! real {
    ($t:ty) => {
        impl Real for $t {
            #[inline(always)] fn of(x: f64) -> Self { x as $t }
            #[inline(always)] fn f64(self) -> f64 { self as f64 }
            #[inline(always)] fn root(self) -> Self { self.sqrt() }
            #[inline(always)] fn whole(self) -> usize { self as i32 as usize }
            #[inline(always)] fn from_whole(x: usize) -> Self { x as i32 as $t }
            #[inline(always)] fn from_i8(x: i8) -> Self { x as $t }
        }
    };
}
real!(f32);
real!(f64);

pub type V<T> = [T; 3];
#[inline(always)] pub fn add<T: Real>(a: V<T>, b: V<T>) -> V<T> { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
#[inline(always)] pub fn sub<T: Real>(a: V<T>, b: V<T>) -> V<T> { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
#[inline(always)] pub fn mul<T: Real>(a: V<T>, s: T) -> V<T> { [a[0] * s, a[1] * s, a[2] * s] }
/// a + b * s
#[inline(always)] pub fn madd<T: Real>(a: V<T>, b: V<T>, s: T) -> V<T> { [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s] }
#[inline(always)] pub fn dot<T: Real>(a: V<T>, b: V<T>) -> T { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
#[inline(always)] pub fn cross<T: Real>(a: V<T>, b: V<T>) -> V<T> {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
#[inline(always)] pub fn unit<T: Real>(a: V<T>) -> V<T> {
    let l = dot(a, a).root();
    if l < T::of(1e-9) { [T::of(0.0), T::of(0.0), T::of(1.0)] } else { mul(a, T::of(1.0) / l) }
}

/// For the benchmark only; the engine's random numbers are step 5.3's.
#[derive(Clone)]
pub struct Rng(pub u64);
impl Rng {
    pub fn new(seed: u64) -> Rng { Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) ^ 0x9E3779B97F4A7C15) }
    #[inline(always)] pub fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    #[inline(always)] pub fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
}
