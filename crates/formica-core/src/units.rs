//! Lengths of the voxel grid and the integer units soil is counted in (plan 3.3).

/// Ledger units in one mm3 of undisturbed soil. Every voxel size on the ladder and every
/// pellet is a whole number of them.
pub const UNITS_PER_MM3: u32 = 64_000;
/// `PELLET_VOL`, 0.25 mm3. One pellet, wherever it is and however loose.
pub const PELLET: u32 = UNITS_PER_MM3 / 4;
/// Fixed-point positions, for distances that compare exactly: 1,024 to the mm.
pub const FINE: i64 = 1024;
/// `DROP_REACH`, 1.5 mm: how far from its point an edit may put or take soil.
pub const REACH: i64 = FINE * 3 / 2;
pub type Fine = [i64; 3];
#[inline] pub fn fine(mm: [f64; 3]) -> Fine { mm.map(|x| (x * FINE as f64 + 0.5).floor() as i64) }

/// `GEOM_RES`, the ladder of OPEN-DECISIONS D57.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Res { Mm1, Half, Quarter }

impl Res {
    pub const ALL: [Res; 3] = [Res::Mm1, Res::Half, Res::Quarter];
    /// Voxels to the mm.
    #[inline] pub const fn per_mm(self) -> i32 { match self { Res::Mm1 => 1, Res::Half => 2, Res::Quarter => 4 } }
    #[inline] pub fn mm(self) -> f64 { 1.0 / self.per_mm() as f64 }
    /// The voxel a point lies in, and the middle of a voxel.
    #[inline] pub fn voxel(self, p: Fine) -> [i32; 3] { p.map(|x| x.div_euclid(FINE / self.per_mm() as i64) as i32) }
    #[inline] pub fn middle(self, v: [i32; 3]) -> Fine { v.map(|c| (2 * c as i64 + 1) * (FINE / 2 / self.per_mm() as i64)) }
    /// Units in one voxel of undisturbed soil: 64,000, 8,000 or 1,000.
    #[inline] pub const fn units(self) -> u32 { let n = self.per_mm() as u32; UNITS_PER_MM3 / (n * n * n) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_pellet_is_a_whole_number_of_voxels_at_the_finest_step() {
        assert_eq!(Res::ALL.map(Res::units), [64_000, 8_000, 1_000]);
        assert_eq!(PELLET / Res::Quarter.units(), 16);
        assert_eq!(PELLET % Res::Quarter.units(), 0);
    }
}
