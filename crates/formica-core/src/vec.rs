//! Places and directions in mm, in 32-bit floats: at the far end of a 2,560 mm arena one
//! still tells a quarter of a micrometre apart.
pub type P = [f32; 3];
#[inline(always)] pub fn add(a: P, b: P) -> P { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
#[inline(always)] pub fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
#[inline(always)] pub fn mul(a: P, s: f32) -> P { [a[0] * s, a[1] * s, a[2] * s] }
/// a + b * s
#[inline(always)] pub fn madd(a: P, b: P, s: f32) -> P { [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s] }
#[inline(always)] pub fn dot(a: P, b: P) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
#[inline(always)] pub fn cross(a: P, b: P) -> P { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
#[inline(always)] pub fn unit(a: P) -> P {
    let l = dot(a, a).sqrt();
    if l < 1e-9 { [0.0, 0.0, 1.0] } else { mul(a, 1.0 / l) }
}
