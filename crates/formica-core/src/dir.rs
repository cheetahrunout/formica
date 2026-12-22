//! Where a brick of 8x8x8 voxels is kept: a dense table of nodes of 64x64x64 voxels, and 512
//! entries for each node that has any (plan 3.1, *Directory*). Two look-ups, no hashing, and
//! no order that memory decides.
use crate::store::Vox;

#[derive(Clone)]
pub struct Directory {
    /// Nodes along each axis.
    n: [usize; 3],
    /// One more than the number of a node's table; 0 for none, so that untouched memory stays so.
    top: Vec<u32>,
    table: Vec<u32>,
    /// What every brick has that was never set.
    rest: u32,
}

impl Directory {
    pub fn new(voxels: Vox, rest: u32) -> Directory {
        let n = voxels.map(|n| (n as usize).div_ceil(64));
        Directory { n, top: vec![0; n[0] * n[1] * n[2]], table: vec![], rest }
    }
    /// The entry of the brick that holds a voxel, which must lie inside the world.
    #[inline(always)] pub fn at(&self, x: usize, y: usize, z: usize) -> u32 {
        let t = self.top[(x >> 6) + self.n[0] * ((y >> 6) + self.n[1] * (z >> 6))];
        if t == 0 { return self.rest; }
        self.table[(t as usize - 1) * 512 + (x >> 3 & 7 | (y >> 3 & 7) << 3 | (z >> 3 & 7) << 6)]
    }
    /// The entry of a brick, by its own coordinates.
    #[inline] pub fn brick(&self, b: Vox) -> u32 { self.at(b[0] as usize * 8, b[1] as usize * 8, b[2] as usize * 8) }
    pub fn set(&mut self, b: Vox, e: u32) {
        let [x, y, z] = b.map(|c| c as usize);
        let t = (x >> 3) + self.n[0] * ((y >> 3) + self.n[1] * (z >> 3));
        if self.top[t] == 0 {
            if e == self.rest { return; }
            self.table.resize(self.table.len() + 512, self.rest);
            self.top[t] = (self.table.len() / 512) as u32;
        }
        self.table[(self.top[t] as usize - 1) * 512 + (x & 7 | (y & 7) << 3 | (z & 7) << 6)] = e;
    }
    /// Every brick whose entry is not the usual one, in the order of their coordinates.
    pub fn set_bricks(&self) -> impl Iterator<Item = Vox> + '_ {
        let [nx, ny, nz] = self.n;
        (0..nz * 8).flat_map(move |z| (0..ny * 8).flat_map(move |y| (0..nx).filter_map(move |x| {
            let t = self.top[x + nx * (y / 8 + ny * (z / 8))];
            (t != 0).then(|| (x, y, z, t as usize - 1))
        }))).flat_map(move |(x, y, z, t)| {
            let row = t * 512 + 8 * (y % 8) + 64 * (z % 8);
            (0..8).filter(move |i| self.table[row + i] != self.rest).map(move |i| [(x * 8 + i) as i32, y as i32, z as i32])
        })
    }
    pub fn bytes(&self) -> usize { 4 * (self.top.len() + self.table.len()) }
}

/// Things kept by number, with the numbers given back used again, last first.
#[derive(Clone)]
pub struct Pool<T> { items: Vec<T>, spare: Vec<u32> }
impl<T> Default for Pool<T> { fn default() -> Self { Pool { items: vec![], spare: vec![] } } }
impl<T> std::ops::Index<u32> for Pool<T> { type Output = T; #[inline(always)] fn index(&self, i: u32) -> &T { &self.items[i as usize] } }
impl<T> std::ops::IndexMut<u32> for Pool<T> { #[inline(always)] fn index_mut(&mut self, i: u32) -> &mut T { &mut self.items[i as usize] } }
impl<T> Pool<T> {
    pub fn take(&mut self, x: T) -> u32 {
        if let Some(i) = self.spare.pop() { self.items[i as usize] = x; return i; }
        self.items.push(x);
        self.items.len() as u32 - 1
    }
    pub fn give_back(&mut self, i: u32) { self.spare.push(i); }
    pub fn used(&self) -> usize { self.items.len() - self.spare.len() }
    pub fn bytes(&self) -> usize { self.items.len() * size_of::<T>() + 4 * self.spare.len() }
}
