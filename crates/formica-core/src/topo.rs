//! Does one voxel turning solid cut open space in two? Open space is 6-connected and solid
//! 26-connected (spec 08, *3D notes*; Bertrand & Malandain 1994). A flag for the log: no
//! edit is refused for topology (OPEN-DECISIONS X6, D8).

/// The 27 voxels around one, x fastest, then y, then z; bit 13 is the middle. Set: solid.
pub type Around = u32;
pub const MIDDLE: u32 = 13;
const ALL: u32 = (1 << 27) - 1;

/// Bits whose x, y or z is at the low or high side.
const fn side(axis: u32, at: u32) -> u32 {
    let mut m = 0;
    let mut i = 0;
    while i < 27 {
        let c = [i % 3, i / 3 % 3, i / 9];
        if c[axis as usize] == at { m |= 1 << i; }
        i += 1;
    }
    m
}
const X0: u32 = side(0, 0);
const X2: u32 = side(0, 2);
const Y0: u32 = side(1, 0);
const Y2: u32 = side(1, 2);
/// The six that share a face with the middle, and the eighteen that share a face or an edge.
pub const FACES: u32 = 1 << 4 | 1 << 10 | 1 << 12 | 1 << 14 | 1 << 16 | 1 << 22;
const CORNERS: u32 = 1 << 0 | 1 << 2 | 1 << 6 | 1 << 8 | 1 << 18 | 1 << 20 | 1 << 24 | 1 << 26;
const EIGHTEEN: u32 = ALL & !CORNERS & !(1 << MIDDLE);

/// One step along x (both ways), y, z, for a set of the 27.
#[inline] const fn along_x(m: u32) -> u32 { (m & !X2) << 1 | (m & !X0) >> 1 }
#[inline] const fn along_y(m: u32) -> u32 { (m & !Y2) << 3 | (m & !Y0) >> 3 }
#[inline] const fn along_z(m: u32) -> u32 { (m << 9 | m >> 9) & ALL }

#[inline]
fn grow(mut part: u32, within: u32, step: impl Fn(u32) -> u32) -> u32 {
    loop {
        let next = (part | step(part)) & within;
        if next == part { return part; }
        part = next;
    }
}

/// In how many pieces the open space that shares a face with the middle would be, close by,
/// without the middle. Two or more: filling it may close a way. None: it was a hole of its own.
#[inline]
pub fn open_parts(solid: Around) -> u32 {
    let open = !solid & EIGHTEEN;
    let mut left = open & FACES;
    let mut n = 0;
    while left != 0 {
        let part = grow(left & left.wrapping_neg(), open, |m| along_x(m) | along_y(m) | along_z(m));
        left &= !part;
        n += 1;
    }
    n
}

/// In how many pieces the solid around the middle is. Two or more: digging the middle away
/// may leave a lump that is attached to nothing.
#[inline]
pub fn solid_parts(solid: Around) -> u32 {
    let mut left = solid & ALL & !(1 << MIDDLE);
    let within = left;
    let mut n = 0;
    while left != 0 {
        let part = grow(left & left.wrapping_neg(), within, |m| {
            let m = m | along_x(m);
            let m = m | along_y(m);
            m | along_z(m)
        });
        left &= !part;
        n += 1;
    }
    n
}

/// Neither open space nor solid changes its connections when the middle changes.
#[inline]
pub fn is_simple(solid: Around) -> bool { open_parts(solid) == 1 && solid_parts(solid) == 1 }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::spread;

    /// Plan gate 1.1's other opinion: a flood over coordinates, sharing nothing with the above.
    fn count(cells: &[[i32; 3]], near: impl Fn([i32; 3], [i32; 3]) -> bool, start: impl Fn([i32; 3]) -> bool) -> u32 {
        let mut seen = vec![false; cells.len()];
        let mut n = 0;
        for s in 0..cells.len() {
            if seen[s] || !start(cells[s]) { continue; }
            n += 1;
            seen[s] = true;
            let mut todo = vec![s];
            while let Some(i) = todo.pop() {
                for j in 0..cells.len() { if !seen[j] && near(cells[i], cells[j]) { seen[j] = true; todo.push(j); } }
            }
        }
        n
    }
    fn brute(solid: Around) -> (u32, u32) {
        let mut open = vec![];
        let mut hard = vec![];
        for z in -1..2i32 { for y in -1..2i32 { for x in -1..2i32 {
            if (x, y, z) == (0, 0, 0) { continue; }
            let i = (x + 1) + 3 * (y + 1) + 9 * (z + 1);
            if solid >> i & 1 == 1 { hard.push([x, y, z]); } else if x.abs() + y.abs() + z.abs() <= 2 { open.push([x, y, z]); }
        }}}
        let far = |a: [i32; 3], b: [i32; 3]| [0, 1, 2].map(|k| (a[k] - b[k]).abs());
        (count(&open, |a, b| far(a, b).iter().sum::<i32>() == 1, |a| a.iter().map(|v| v.abs()).sum::<i32>() == 1),
         count(&hard, |a, b| *far(a, b).iter().max().unwrap() == 1, |_| true))
    }

    /// Gate 1.1: a million neighbourhoods, from nearly empty to nearly full.
    #[test]
    fn agrees_with_brute_force() {
        for i in 0..1_000_000u64 {
            let (a, b, c) = (spread(1, i) as u32, spread(2, i) as u32, spread(3, i) as u32);
            let s = match i % 5 { 0 => a, 1 => a & b, 2 => a | b, 3 => a & b & c, _ => a | b | c } & ALL;
            assert_eq!((open_parts(s), solid_parts(s)), brute(s), "{s:027b}");
        }
    }
    #[test]
    fn a_plug_in_a_tunnel_is_flagged_and_a_dead_end_is_not() {
        let tunnel = ALL & !(1 << 12 | 1 << 13 | 1 << 14);
        assert_eq!(open_parts(tunnel), 2);
        assert_eq!(open_parts(tunnel | 1 << 12), 1);
        assert_eq!(open_parts(tunnel | 1 << 12 | 1 << 14), 0);
        assert!(!is_simple(tunnel) && is_simple(tunnel | 1 << 12));
    }
}
