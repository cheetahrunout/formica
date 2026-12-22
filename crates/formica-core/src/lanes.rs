//! Four 32-bit floats at a time. Addition, multiplication, division and square root are
//! exact to the last bit in the standard, so a lane gives what the plain code gives, on
//! x86-64 and in wasm alike. Nothing here may use a fused multiply-add or an estimate.
//! The only unsafe code of the engine.
#![allow(unsafe_code)]
use crate::vec::P;
use std::ops::{Add, Div, Mul, Sub};

#[cfg(target_arch = "x86_64")]
mod imp {
    use std::arch::x86_64::*;
    pub type R = __m128;
    // Safety, for all of these: SSE2 is part of every x86-64 machine.
    #[inline(always)] pub fn load(a: [f32; 4]) -> R { unsafe { _mm_loadu_ps(a.as_ptr()) } }
    #[inline(always)] pub fn store(a: R) -> [f32; 4] { let mut o = [0.0; 4]; unsafe { _mm_storeu_ps(o.as_mut_ptr(), a) }; o }
    #[inline(always)] pub fn splat(a: f32) -> R { unsafe { _mm_set1_ps(a) } }
    #[inline(always)] pub fn whole(a: [i32; 4]) -> R { unsafe { _mm_cvtepi32_ps(_mm_loadu_si128(a.as_ptr().cast())) } }
    #[inline(always)] pub fn cut(a: R) -> [i32; 4] { let mut o = [0; 4]; unsafe { _mm_storeu_si128(o.as_mut_ptr().cast(), _mm_cvttps_epi32(a)) }; o }
    #[inline(always)] pub fn add(a: R, b: R) -> R { unsafe { _mm_add_ps(a, b) } }
    #[inline(always)] pub fn sub(a: R, b: R) -> R { unsafe { _mm_sub_ps(a, b) } }
    #[inline(always)] pub fn mul(a: R, b: R) -> R { unsafe { _mm_mul_ps(a, b) } }
    #[inline(always)] pub fn div(a: R, b: R) -> R { unsafe { _mm_div_ps(a, b) } }
    #[inline(always)] pub fn root(a: R) -> R { unsafe { _mm_sqrt_ps(a) } }
    #[inline(always)] pub fn less(a: R, b: R) -> R { unsafe { _mm_cmplt_ps(a, b) } }
    #[inline(always)] pub fn pick(m: R, a: R, b: R) -> R { unsafe { _mm_or_ps(_mm_and_ps(m, a), _mm_andnot_ps(m, b)) } }
    #[inline(always)] pub fn bits(m: R) -> u32 { unsafe { _mm_movemask_ps(m) as u32 } }
    #[inline(always)] pub fn bytes(a: [u64; 4]) -> [R; 8] {
        unsafe {
            let [a, b, c, d] = a.map(|x| _mm_set_epi64x(0, x as i64));
            let (ab, cd) = (_mm_unpacklo_epi8(a, b), _mm_unpacklo_epi8(c, d));
            // Four bytes of the four for each place, and each then the top of a word of 32 bits.
            let (lo, hi) = (_mm_unpacklo_epi16(ab, cd), _mm_unpackhi_epi16(ab, cd));
            let up = |x: __m128i| { let (l, h) = (_mm_unpacklo_epi8(x, x), _mm_unpackhi_epi8(x, x)); [_mm_unpacklo_epi16(l, l), _mm_unpackhi_epi16(l, l), _mm_unpacklo_epi16(h, h), _mm_unpackhi_epi16(h, h)] };
            let ([p, q, r, s], [t, u, v, w]) = (up(lo), up(hi));
            [p, q, r, s, t, u, v, w].map(|x| _mm_cvtepi32_ps(_mm_srai_epi32::<24>(x)))
        }
    }
}
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod imp {
    use std::arch::wasm32::*;
    pub type R = v128;
    #[inline(always)] pub fn load(a: [f32; 4]) -> R { f32x4(a[0], a[1], a[2], a[3]) }
    #[inline(always)] pub fn store(a: R) -> [f32; 4] { [f32x4_extract_lane::<0>(a), f32x4_extract_lane::<1>(a), f32x4_extract_lane::<2>(a), f32x4_extract_lane::<3>(a)] }
    #[inline(always)] pub fn splat(a: f32) -> R { f32x4_splat(a) }
    #[inline(always)] pub fn whole(a: [i32; 4]) -> R { f32x4_convert_i32x4(i32x4(a[0], a[1], a[2], a[3])) }
    #[inline(always)] pub fn cut(a: R) -> [i32; 4] { let i = i32x4_trunc_sat_f32x4(a); [i32x4_extract_lane::<0>(i), i32x4_extract_lane::<1>(i), i32x4_extract_lane::<2>(i), i32x4_extract_lane::<3>(i)] }
    #[inline(always)] pub fn add(a: R, b: R) -> R { f32x4_add(a, b) }
    #[inline(always)] pub fn sub(a: R, b: R) -> R { f32x4_sub(a, b) }
    #[inline(always)] pub fn mul(a: R, b: R) -> R { f32x4_mul(a, b) }
    #[inline(always)] pub fn div(a: R, b: R) -> R { f32x4_div(a, b) }
    #[inline(always)] pub fn root(a: R) -> R { f32x4_sqrt(a) }
    #[inline(always)] pub fn less(a: R, b: R) -> R { f32x4_lt(a, b) }
    #[inline(always)] pub fn pick(m: R, a: R, b: R) -> R { v128_bitselect(a, b, m) }
    #[inline(always)] pub fn bits(m: R) -> u32 { i32x4_bitmask(m) as u32 }
    #[inline(always)] pub fn bytes(a: [u64; 4]) -> [R; 8] {
        let [a, b, c, d] = a.map(|x| u64x2(x, 0));
        let lo = |a, b| i8x16_shuffle::<0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23>(a, b);
        let (ab, cd) = (lo(a, b), lo(c, d));
        let (lo, hi) = (i16x8_shuffle::<0, 8, 1, 9, 2, 10, 3, 11>(ab, cd), i16x8_shuffle::<4, 12, 5, 13, 6, 14, 7, 15>(ab, cd));
        let up = |x: v128| { let (l, h) = (i16x8_extend_low_i8x16(x), i16x8_extend_high_i8x16(x)); [i32x4_extend_low_i16x8(l), i32x4_extend_high_i16x8(l), i32x4_extend_low_i16x8(h), i32x4_extend_high_i16x8(h)] };
        let ([p, q, r, s], [t, u, v, w]) = (up(lo), up(hi));
        [p, q, r, s, t, u, v, w].map(|x| f32x4_convert_i32x4(x))
    }
}
#[cfg(not(any(target_arch = "x86_64", all(target_arch = "wasm32", target_feature = "simd128"))))]
mod imp {
    pub type R = [f32; 4];
    #[inline(always)] fn each(f: impl Fn(usize) -> f32) -> R { [f(0), f(1), f(2), f(3)] }
    #[inline(always)] pub fn load(a: [f32; 4]) -> R { a }
    #[inline(always)] pub fn store(a: R) -> [f32; 4] { a }
    #[inline(always)] pub fn splat(a: f32) -> R { [a; 4] }
    #[inline(always)] pub fn whole(a: [i32; 4]) -> R { a.map(|x| x as f32) }
    #[inline(always)] pub fn cut(a: R) -> [i32; 4] { a.map(|x| x as i32) }
    #[inline(always)] pub fn add(a: R, b: R) -> R { each(|i| a[i] + b[i]) }
    #[inline(always)] pub fn sub(a: R, b: R) -> R { each(|i| a[i] - b[i]) }
    #[inline(always)] pub fn mul(a: R, b: R) -> R { each(|i| a[i] * b[i]) }
    #[inline(always)] pub fn div(a: R, b: R) -> R { each(|i| a[i] / b[i]) }
    #[inline(always)] pub fn root(a: R) -> R { a.map(f32::sqrt) }
    #[inline(always)] pub fn less(a: R, b: R) -> R { each(|i| if a[i] < b[i] { 1.0 } else { 0.0 }) }
    #[inline(always)] pub fn pick(m: R, a: R, b: R) -> R { each(|i| if m[i] != 0.0 { a[i] } else { b[i] }) }
    #[inline(always)] pub fn bits(m: R) -> u32 { (0..4).map(|i| ((m[i] != 0.0) as u32) << i).sum() }
    #[inline(always)] pub fn bytes(a: [u64; 4]) -> [R; 8] { [0, 1, 2, 3, 4, 5, 6, 7].map(|k| a.map(|x| (x >> (8 * k)) as i8 as f32)) }
}

#[derive(Clone, Copy)] pub struct F4(imp::R);
impl F4 {
    #[inline(always)] pub fn of(a: [f32; 4]) -> F4 { F4(imp::load(a)) }
    #[inline(always)] pub fn all(a: f32) -> F4 { F4(imp::splat(a)) }
    #[inline(always)] pub fn from_whole(a: [i32; 4]) -> F4 { F4(imp::whole(a)) }
    #[inline(always)] pub fn get(self) -> [f32; 4] { imp::store(self.0) }
    /// Eight signed bytes for each lane, lowest first: the first of all four lanes, and so on.
    #[inline(always)] pub fn from_bytes(a: [u64; 4]) -> [F4; 8] { imp::bytes(a).map(F4) }
    /// Towards zero.
    #[inline(always)] pub fn whole(self) -> [i32; 4] { imp::cut(self.0) }
    #[inline(always)] pub fn root(self) -> F4 { F4(imp::root(self.0)) }
    #[inline(always)] pub fn less(self, b: F4) -> Mask { Mask(imp::less(self.0, b.0)) }
}
#[derive(Clone, Copy)] pub struct Mask(imp::R);
impl Mask {
    #[inline(always)] pub fn pick(self, a: F4, b: F4) -> F4 { F4(imp::pick(self.0, a.0, b.0)) }
    #[inline(always)] pub fn bits(self) -> u32 { imp::bits(self.0) }
}
impl Add for F4 { type Output = F4; #[inline(always)] fn add(self, b: F4) -> F4 { F4(imp::add(self.0, b.0)) } }
impl Sub for F4 { type Output = F4; #[inline(always)] fn sub(self, b: F4) -> F4 { F4(imp::sub(self.0, b.0)) } }
impl Mul for F4 { type Output = F4; #[inline(always)] fn mul(self, b: F4) -> F4 { F4(imp::mul(self.0, b.0)) } }
impl Div for F4 { type Output = F4; #[inline(always)] fn div(self, b: F4) -> F4 { F4(imp::div(self.0, b.0)) } }

pub type P4 = [F4; 3];
#[inline(always)] pub fn p4(v: [P; 4]) -> P4 { [0, 1, 2].map(|k| F4::of([v[0][k], v[1][k], v[2][k], v[3][k]])) }
#[inline(always)] pub fn all4(v: P) -> P4 { v.map(F4::all) }
#[inline(always)] pub fn lane(v: P4, i: usize) -> P { v.map(|x| x.get()[i]) }
#[inline(always)] pub fn dot4(a: P4, b: P4) -> F4 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
#[inline(always)] pub fn madd4(a: P4, b: P4, s: F4) -> P4 { [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s] }
#[inline(always)] pub fn unit4(a: P4) -> P4 {
    let l = dot4(a, a).root();
    let small = l.less(F4::all(1e-9));
    let k = F4::all(1.0) / l;
    let z = F4::all(0.0);
    [small.pick(z, a[0] * k), small.pick(z, a[1] * k), small.pick(F4::all(1.0), a[2] * k)]
}
