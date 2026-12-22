//! What fills space (spec 01; plan 3.1, *Storage*). The undisturbed world is a function of
//! position; only what differs from it is stored, in bricks of 8x8x8 voxels of one bit each,
//! with the material beside it only where a solid is not the one the function gives.
//!
//! Voxel coordinates: x and y horizontal, z up, all from 0. The first voxel above the
//! undisturbed ground is `Shape::level`.
use crate::units::*;
use std::collections::BTreeMap;

pub type Vox = [i32; 3];

/// Air and four solids (spec 01 step 8). There is no rock, and no nest: one kind of air.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Material { Air, Soil, Spoil, Fill, Glass }
use Material::*;

impl Material {
    /// Total on purpose: a new material does not compile until both are decided.
    #[inline] pub const fn is_solid(self) -> bool { match self { Air => false, Soil | Spoil | Fill | Glass => true } }
    #[inline] pub const fn is_diggable(self) -> bool { match self { Air | Glass => false, Soil | Spoil | Fill => true } }
    /// The two bits a solid is stored in.
    #[inline] const fn code(self) -> u64 { match self { Air | Soil => 0, Spoil => 1, Fill => 2, Glass => 3 } }
    #[inline] const fn solid(code: u64) -> Material { match code { 0 => Soil, 1 => Spoil, 2 => Fill, _ => Glass } }
}

/// The size of the world and what it is made of before anyone digs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shape {
    pub res: Res,
    /// Voxels along x, y and z.
    pub n: Vox,
    pub level: i32,
    /// The slab (spec 01 step 7): soil only for y in this range, glass on either side of it.
    pub soil_y: Option<(i32, i32)>,
}
impl Shape {
    /// All in whole mm. `thickness`: `NEST_THICKNESS`, or none for the full volume.
    pub fn new(res: Res, arena: [i32; 2], soil_depth: i32, air_height: i32, thickness: Option<i32>) -> Shape {
        let k = res.per_mm();
        let soil_y = thickness.filter(|&t| t < arena[1]).map(|t| { let lo = (arena[1] * k - t * k) / 2; (lo, lo + t * k) });
        Shape { res, n: [arena[0] * k, arena[1] * k, (soil_depth + air_height) * k], level: soil_depth * k, soil_y }
    }
    /// The default world: `ARENA_X`, `ARENA_Y`, `SOIL_DEPTH`, `AIR_HEIGHT`.
    pub fn standard(res: Res) -> Shape { Shape::new(res, [2560, 2560], 1000, 320, None) }
    #[inline] pub fn holds(&self, v: Vox) -> bool { (0..3).all(|k| v[k] >= 0 && v[k] < self.n[k]) }
    /// What the undisturbed world has at a voxel inside it.
    #[inline] pub fn before(&self, v: Vox) -> Material {
        if v[2] >= self.level { return Air; }
        match self.soil_y { Some((lo, hi)) if v[1] < lo || v[1] >= hi => Glass, _ => Soil }
    }
}

/// 8x8x8 bits, one word per layer of z; x is the lowest three bits of the place, y the next.
pub type Bits = [u64; 8];
const EMPTY: Bits = [0; 8];
const FULL: Bits = [!0; 8];
/// A material for each voxel, as two layers of bits (`Material::code`).
type Plane = [Bits; 2];

/// Table entries that are not the number of a brick.
const AS_BEFORE: u32 = u32::MAX;
const ALL_AIR: u32 = u32::MAX - 1;
const NO_PLANE: u32 = u32::MAX;
const NO_NODE: u32 = u32::MAX;

/// Things kept by number, with the numbers given back used again, last first.
#[derive(Clone)]
struct Pool<T> { items: Vec<T>, spare: Vec<u32> }
impl<T: Copy> Pool<T> {
    const fn new() -> Self { Pool { items: vec![], spare: vec![] } }
    fn take(&mut self, x: T) -> u32 {
        if let Some(i) = self.spare.pop() { self.items[i as usize] = x; return i; }
        self.items.push(x);
        self.items.len() as u32 - 1
    }
    fn give_back(&mut self, i: u32) { self.spare.push(i); }
    fn used(&self) -> usize { self.items.len() - self.spare.len() }
}

#[derive(Clone, Copy)]
struct Brick { solid: Bits, plane: u32 }

/// Units of soil at one place, by what they are. A place can hold a mixture: a pellet pressed
/// onto the crumbs a dig left buries them. (With one material to a place, nothing could be put
/// back into a tunnel dug at 1 mm, where every dig leaves crumbs. Tried, 2026-12-22.)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Held { pub soil: u32, pub spoil: u32, pub fill: u32 }
impl Held {
    pub const NONE: Held = Held { soil: 0, spoil: 0, fill: 0 };
    pub fn only(of: Material, units: u32) -> Held { let mut h = Held::NONE; *h.of(of) = units; h }
    pub fn units(&self) -> u32 { self.soil + self.spoil + self.fill }
    pub(crate) fn of(&mut self, m: Material) -> &mut u32 { match m { Soil => &mut self.soil, Spoil => &mut self.spoil, Fill => &mut self.fill, Air | Glass => unreachable!("holds no soil") } }
    /// Takes up to `units` away, the loosest first; what it took.
    pub(crate) fn take(&mut self, units: u32) -> u32 {
        let mut left = units;
        for m in [&mut self.spoil, &mut self.fill, &mut self.soil] { let u = left.min(*m); *m -= u; left -= u; }
        units - left
    }
}

#[derive(Clone)]
pub struct Store {
    pub shape: Shape,
    /// Units in a full voxel of loose spoil: a voxel's units over `SPOIL_BULK`, rounded once.
    spoil_full: u32,
    /// Nodes of 64x64x64 voxels along each axis, and for each the number of its table.
    nodes: [usize; 3],
    top: Vec<u32>,
    /// 512 entries per node: a brick's number, `AS_BEFORE` or `ALL_AIR`.
    table: Vec<u32>,
    bricks: Pool<Brick>,
    planes: Pool<Plane>,
    /// Places partly full, by voxel number. Ordered, so that every pass over it is the same.
    parts: BTreeMap<u64, Held>,
    stock: Stock,
    /// Units taken out while the world was built, which the ledger never held.
    opened: i64,
}

/// Units of soil by where they are, kept up by every change. `soil` counts from the world as
/// built, so it is minus what was dug. The four add up to nothing, always.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Stock { pub soil: i64, pub spoil: i64, pub fill: i64, pub carried: i64 }
impl Stock {
    pub fn sum(&self) -> i64 { self.soil + self.spoil + self.fill + self.carried }
    fn add(&mut self, h: Held, sign: i64) {
        self.soil += sign * h.soil as i64;
        self.spoil += sign * h.spoil as i64;
        self.fill += sign * h.fill as i64;
    }
}

#[inline] fn split(v: Vox) -> (Vox, usize, u32) {
    (v.map(|c| c >> 3), (v[2] & 7) as usize, (v[0] & 7 | (v[1] & 7) << 3) as u32)
}

impl Store {
    pub fn new(shape: Shape, spoil_bulk: f64) -> Store {
        assert!((1.0..=2.0).contains(&spoil_bulk), "SPOIL_BULK {spoil_bulk}");
        let nodes = shape.n.map(|n| (n as usize).div_ceil(64));
        assert!(shape.level % 8 == 0, "the ground lies between two layers of bricks");
        Store { shape, spoil_full: (shape.res.units() as f64 / spoil_bulk).round() as u32, nodes, top: vec![NO_NODE; nodes[0] * nodes[1] * nodes[2]],
                table: vec![], bricks: Pool::new(), planes: Pool::new(), parts: BTreeMap::new(), stock: Stock::default(), opened: 0 }
    }

    /// Units in a full voxel of a material.
    #[inline] pub fn full(&self, m: Material) -> u32 { match m { Spoil => self.spoil_full, Soil | Fill => self.shape.res.units(), Air | Glass => 0 } }
    pub fn stock(&self) -> Stock { self.stock }
    pub(crate) fn carry(&mut self, units: i64) { self.stock.carried += units; }
    #[inline] fn number(&self, v: Vox) -> u64 { let n = self.shape.n; (v[2] as u64 * n[1] as u64 + v[1] as u64) * n[0] as u64 + v[0] as u64 }
    fn place(&self, number: u64) -> Vox { let n = self.shape.n.map(|x| x as u64); [(number % n[0]) as i32, (number / n[0] % n[1]) as i32, (number / n[0] / n[1]) as i32] }

    /// Bricks along each axis.
    pub fn brick_grid(&self) -> Vox { self.shape.n.map(|n| (n + 7) >> 3) }
    #[inline] fn slot(&self, b: Vox) -> (usize, usize) {
        let n = b.map(|c| (c >> 3) as usize);
        (n[0] + self.nodes[0] * (n[1] + self.nodes[1] * n[2]), ((b[0] & 7) + 8 * (b[1] & 7) + 64 * (b[2] & 7)) as usize)
    }
    #[inline] fn entry(&self, b: Vox) -> u32 {
        let (t, i) = self.slot(b);
        match self.top[t] { NO_NODE => AS_BEFORE, n => self.table[n as usize * 512 + i] }
    }
    fn set_entry(&mut self, b: Vox, e: u32) {
        let (t, i) = self.slot(b);
        if self.top[t] == NO_NODE {
            self.top[t] = (self.table.len() / 512) as u32;
            self.table.resize(self.table.len() + 512, AS_BEFORE);
        }
        self.table[self.top[t] as usize * 512 + i] = e;
    }
    /// The undisturbed brick: its solid voxels and which of them are glass. Voxels past the
    /// world's edge count as solid.
    fn before(&self, b: Vox) -> (Bits, Bits) {
        let s = &self.shape;
        let mut solid = if b[2] * 8 < s.level { FULL } else { EMPTY };
        let mut glass = EMPTY;
        if let (Some((lo, hi)), true) = (s.soil_y, b[2] * 8 < s.level) {
            let rows = (0..8).filter(|r| { let y = b[1] * 8 + r; y < lo || y >= hi }).fold(0u64, |m, r| m | 0xFF << (8 * r));
            glass = [rows; 8];
        }
        if (0..3).any(|k| s.n[k] - b[k] * 8 < 8) { let p = self.past_edge(b); for z in 0..8 { solid[z] |= p[z]; } }
        (solid, glass)
    }
    /// The voxels of a brick that lie outside the world.
    fn past_edge(&self, b: Vox) -> Bits {
        let mut out = EMPTY;
        for k in 0..3 {
            let past = self.shape.n[k] - b[k] * 8;
            if past < 8 { for (z, w) in out.iter_mut().enumerate() { for i in 0..64 { if [i & 7, i >> 3, z as i32][k] >= past { *w |= 1 << i; } } } }
        }
        out
    }
    /// Which voxels of a brick are solid. Outside the world everything is.
    #[inline] pub fn solid_bits(&self, b: Vox) -> Bits {
        let g = self.brick_grid();
        if (0..3).any(|k| b[k] < 0 || b[k] >= g[k]) { return FULL; }
        match self.entry(b) { AS_BEFORE => self.before(b).0, ALL_AIR => EMPTY, i => self.bricks.items[i as usize].solid }
    }

    /// Solid, or outside the world.
    #[inline] pub fn is_solid(&self, v: Vox) -> bool {
        if !self.shape.holds(v) { return true; }
        let (b, z, i) = split(v);
        match self.entry(b) { AS_BEFORE => self.shape.before(v).is_solid(), ALL_AIR => false, k => self.bricks.items[k as usize].solid[z] >> i & 1 == 1 }
    }
    /// What is at a voxel; nothing if it is outside the world, which is not a material (spec 01
    /// step 15). A place less than half full reads as air: `held` tells what lies in it.
    #[inline] pub fn material(&self, v: Vox) -> Option<Material> {
        if !self.shape.holds(v) { return None; }
        let (b, z, i) = split(v);
        Some(match self.entry(b) {
            AS_BEFORE => self.shape.before(v),
            ALL_AIR => Air,
            k => {
                let k = self.bricks.items[k as usize];
                if k.solid[z] >> i & 1 == 0 { Air } else if k.plane == NO_PLANE { self.shape.before(v) } else {
                    let p = &self.planes.items[k.plane as usize];
                    Material::solid(p[0][z] >> i & 1 | (p[1][z] >> i & 1) << 1)
                }
            }
        })
    }
    /// Units of soil at a voxel inside the world, and of what.
    #[inline] pub fn held(&self, v: Vox) -> Held {
        if let Some(p) = if self.parts.is_empty() { None } else { self.parts.get(&self.number(v)) } { return *p; }
        self.full_of(self.material(v).unwrap_or(Air))
    }
    #[inline] fn full_of(&self, m: Material) -> Held { if m.is_diggable() { Held::only(m, self.full(m)) } else { Held::NONE } }
    /// How much of a place is taken up, out of `whole`: whole numbers, so that soil and looser
    /// spoil add up without rounding.
    #[inline] fn taken(&self, h: Held) -> u64 { (h.soil + h.fill) as u64 * self.spoil_full as u64 + h.spoil as u64 * self.shape.res.units() as u64 }
    #[inline] fn whole(&self) -> u64 { self.spoil_full as u64 * self.shape.res.units() as u64 }
    /// Units of a material that still fit beside what a place holds. None in glass.
    #[inline] pub fn room(&self, v: Vox, of: Material) -> u32 {
        let h = self.held(v);
        if h == Held::NONE && self.is_solid(v) { return 0; }
        ((self.whole() - self.taken(h)) / (self.whole() / self.full(of) as u64)) as u32
    }
    /// The 27 voxels around one, as `topo` wants them.
    pub fn around(&self, v: Vox) -> u32 {
        let (b, z, i) = split(v);
        let (x, y) = (i & 7, i >> 3);
        if x > 0 && x < 7 && y > 0 && y < 7 && z > 0 && z < 7 {
            let s = self.solid_bits(b);
            let row = |w: u64, y: u32| (w >> (8 * y + x - 1)) as u32 & 7;
            return (0..3).fold(0, |m, k| { let w = s[z + k - 1]; m | (row(w, y - 1) | row(w, y) << 3 | row(w, y + 1) << 6) << (9 * k) });
        }
        let mut m = 0;
        for k in 0..27 { if self.is_solid([v[0] + k % 3 - 1, v[1] + k / 3 % 3 - 1, v[2] + k / 9 - 1]) { m |= 1 << k; } }
        m
    }

    /// Makes a voxel hold this, whatever it held before, and keeps the ledger. The one place
    /// where the world changes. True if it went from open to solid or back.
    pub(crate) fn put(&mut self, v: Vox, h: Held) -> bool {
        let old = self.material(v).expect("outside the world");
        assert!(old != Glass, "glass never changes");
        assert!(self.taken(h) <= self.whole(), "{h:?} does not fit");
        self.stock.add(self.held(v), -1);
        self.stock.add(h, 1);
        // Solid while at least half full, and then of what takes up most of it.
        let now = if 2 * self.taken(h) < self.whole() { Air } else {
            let (loose, packed) = (h.spoil as u64 * self.shape.res.units() as u64, self.spoil_full as u64);
            if loose >= h.fill.max(h.soil) as u64 * packed { Spoil } else if h.fill >= h.soil { Fill } else { Soil }
        };
        let key = self.number(v);
        if h == self.full_of(now) { self.parts.remove(&key); } else { self.parts.insert(key, h); }
        if now != old { self.set(v, now); }
        now.is_solid() != old.is_solid()
    }

    fn set(&mut self, v: Vox, m: Material) {
        let (b, z, i) = split(v);
        let (solid, glass) = self.before(b);
        let e = match self.entry(b) {
            AS_BEFORE => self.bricks.take(Brick { solid, plane: NO_PLANE }),
            ALL_AIR => self.bricks.take(Brick { solid: EMPTY, plane: NO_PLANE }),
            e => e,
        };
        let mut k = self.bricks.items[e as usize];
        let bit = 1u64 << i;
        if m.is_solid() { k.solid[z] |= bit; } else { k.solid[z] &= !bit; }
        if m.is_solid() && m != self.shape.before(v) && k.plane == NO_PLANE { k.plane = self.planes.take([glass, glass]); }
        if k.plane != NO_PLANE {
            let p = &mut self.planes.items[k.plane as usize];
            for (l, w) in p.iter_mut().enumerate() { if m.code() >> l & 1 == 1 { w[z] |= bit; } else { w[z] &= !bit; } }
            // A plane that says nothing the undisturbed world does not say is given back.
            let p = *p;
            if (0..8).all(|z| k.solid[z] & (!solid[z] | (p[0][z] ^ glass[z]) | (p[1][z] ^ glass[z])) == 0) {
                self.planes.give_back(k.plane);
                k.plane = NO_PLANE;
            }
        }
        // So is a brick. Then equal worlds are stored equally, however they came about.
        let e = if k.plane == NO_PLANE && k.solid == solid { self.bricks.give_back(e); AS_BEFORE }
            else if k.solid == EMPTY { self.bricks.give_back(e); ALL_AIR }
            else { self.bricks.items[e as usize] = k; e };
        self.set_entry(b, e);
    }

    /// Opens soil while the world is built (founding cavity, test nests), a brick at a time.
    /// Not an edit: what it takes away was never in the ledger. Glass stays.
    pub fn open_at_build(&mut self, b: Vox, which: &Bits) {
        assert!(self.stock == Stock::default(), "the world is already in use");
        let (before, glass) = self.before(b);
        let was = self.solid_bits(b);
        let now: Bits = std::array::from_fn(|z| was[z] & !(which[z] & !glass[z] & before[z]) | self.past_edge(b)[z]);
        if now == was { return; }
        self.opened += (0..8).map(|z| (was[z] ^ now[z]).count_ones() as i64).sum::<i64>() * self.full(Soil) as i64;
        if now == EMPTY {
            if let e @ 0..ALL_AIR = self.entry(b) { self.bricks.give_back(e); }
            return self.set_entry(b, ALL_AIR);
        }
        match self.entry(b) {
            AS_BEFORE => { let e = self.bricks.take(Brick { solid: now, plane: NO_PLANE }); self.set_entry(b, e); }
            e => self.bricks.items[e as usize].solid = now,
        }
    }

    /// Every brick that is not as it was, in the order of their coordinates.
    pub fn changed_bricks(&self) -> impl Iterator<Item = Vox> + '_ {
        let [nx, ny, nz] = self.nodes;
        (0..nz * 8).flat_map(move |z| (0..ny * 8).flat_map(move |y| (0..nx).filter_map(move |x| {
            let n = self.top[x + nx * (y / 8 + ny * (z / 8))];
            (n != NO_NODE).then_some((x, y, z, n))
        }))).flat_map(move |(x, y, z, n)| {
            let row = n as usize * 512 + 8 * (y % 8) + 64 * (z % 8);
            (0..8).filter(move |i| self.table[row + i] != AS_BEFORE).map(move |i| [(x * 8 + i) as i32, y as i32, z as i32])
        })
    }
    /// The ledger counted afresh from the world itself and the pellets ants hold, to hold
    /// against `stock`.
    pub fn recount(&self, pellets_held: u32) -> Stock {
        let mut s = Stock { soil: self.opened, carried: pellets_held as i64 * PELLET as i64, ..Stock::default() };
        for b in self.changed_bricks() {
            let before = self.before(b);
            let e = self.entry(b);
            let (solid, plane) = if e == ALL_AIR { (EMPTY, NO_PLANE) } else { let k = self.bricks.items[e as usize]; (k.solid, k.plane) };
            let p = if plane == NO_PLANE { [before.1; 2] } else { self.planes.items[plane as usize] };
            for z in 0..8 {
                let of = |c: u64| solid[z] & (if c & 1 == 1 { p[0][z] } else { !p[0][z] }) & (if c & 2 == 2 { p[1][z] } else { !p[1][z] });
                let soil = |w: u64| w.count_ones() as i64;
                s.soil += (soil(of(0)) - soil(before.0[z] & !before.1[z])) * self.full(Soil) as i64;
                s.spoil += soil(of(1)) * self.full(Spoil) as i64;
                s.fill += soil(of(2)) * self.full(Fill) as i64;
            }
        }
        // A place partly full was counted above as full or as empty.
        for (k, p) in &self.parts {
            s.add(self.full_of(self.material(self.place(*k)).unwrap()), -1);
            s.add(*p, 1);
        }
        s
    }
    pub fn parts(&self) -> impl Iterator<Item = (Vox, Held)> + '_ { self.parts.iter().map(|(k, p)| (self.place(*k), *p)) }

    pub fn memory(&self) -> Memory {
        Memory { directory: 4 * (self.top.len() + self.table.len()), bricks: self.bricks.items.len() * size_of::<Brick>() + 4 * self.bricks.spare.len(),
                 planes: self.planes.items.len() * size_of::<Plane>() + 4 * self.planes.spare.len(), parts: self.parts.len() * size_of::<(u64, Held)>() * 3 / 2,
                 stored: self.bricks.used(), with_plane: self.planes.used() }
    }
}

/// Bytes, and how many bricks they hold.
#[derive(Clone, Copy, Debug)]
pub struct Memory { pub directory: usize, pub bricks: usize, pub planes: usize, pub parts: usize, pub stored: usize, pub with_plane: usize }
impl Memory { pub fn bytes(&self) -> usize { self.directory + self.bricks + self.planes + self.parts } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::spread;

    fn small(res: Res, slab: Option<i32>) -> Shape { Shape::new(res, [40, 24], 16, 16, slab) }

    /// The store against the plainest thing that can hold the same world: a list of voxels.
    #[test]
    fn holds_what_is_put_in_it() {
        for (res, slab) in [(Res::Mm1, None), (Res::Half, Some(5)), (Res::Quarter, None), (Res::Quarter, Some(5))] {
            let shape = small(res, slab);
            let mut s = Store::new(shape, 1.3);
            let all = || (0..shape.n[2]).flat_map(move |z| (0..shape.n[1]).flat_map(move |y| (0..shape.n[0]).map(move |x| [x, y, z])));
            let mut plain: Vec<Held> = all().map(|v| s.full_of(shape.before(v))).collect();
            let at = |v: Vox| ((v[2] * shape.n[1] + v[1]) * shape.n[0] + v[0]) as usize;
            for k in 0..30_000u64 {
                let r = |j: u64, n: i32| (spread(j, k) % n as u64) as i32;
                // Mostly in one corner, so that bricks fill up and empty again.
                let v = if k % 3 == 0 { [r(1, shape.n[0]), r(2, shape.n[1]), r(3, shape.n[2])] } else { [r(1, 12), shape.n[1] / 2 + r(2, 8), shape.level - 6 + r(3, 12)] };
                if shape.before(v) == Glass { continue; }
                let of = [Air, Soil, Spoil, Fill][r(4, 4) as usize];
                // A full place, or up to a third of each.
                let h = if r(5, 3) == 0 { let u = |j, m| r(j, s.full(m) as i32 / 3 + 1) as u32; Held { soil: u(6, Soil), spoil: u(7, Spoil), fill: u(8, Fill) } } else { s.full_of(of) };
                s.put(v, h);
                plain[at(v)] = h;
            }
            let mut stock = Stock::default();
            for v in all() {
                let p = plain[at(v)];
                assert_eq!(s.held(v), p, "{v:?} at {res:?}");
                let volume = [(Spoil, p.spoil), (Fill, p.fill), (Soil, p.soil)].map(|(m, u)| (m, u as f64 / s.full(m) as f64));
                let most = volume.iter().fold(volume[0], |a, b| if b.1 > a.1 + 1e-12 { *b } else { a }).0;
                let solid = shape.before(v) == Glass || volume.iter().map(|x| x.1).sum::<f64>() >= 0.5 - 1e-12;
                assert_eq!(s.is_solid(v), solid);
                assert_eq!(s.material(v), Some(if shape.before(v) == Glass { Glass } else if solid { most } else { Air }));
                assert_eq!(s.solid_bits(v.map(|c| c >> 3))[(v[2] & 7) as usize] >> (v[0] & 7 | (v[1] & 7) << 3) & 1 == 1, solid);
                stock.add(p, 1);
                stock.add(s.full_of(shape.before(v)), -1);
            }
            assert_eq!(s.stock(), stock);
            assert_eq!(s.recount(0), stock);
            for v in all().step_by(7) {
                let m = (0..27).fold(0, |m, k| m | (s.is_solid([v[0] + k % 3 - 1, v[1] + k / 3 % 3 - 1, v[2] + k / 9 - 1]) as u32) << k);
                assert_eq!(s.around(v), m);
            }
            // Put everything back: nothing is left stored.
            for v in all() { let b = shape.before(v); if b != Glass { s.put(v, s.full_of(b)); } }
            assert_eq!((s.memory().stored, s.memory().with_plane, s.parts.len()), (0, 0, 0));
            assert_eq!(s.changed_bricks().count(), 0);
            assert_eq!(s.stock(), Stock::default());
        }
    }
    #[test]
    fn the_slab_has_glass_on_both_sides_of_its_soil() {
        let s = Store::new(Shape::new(Res::Quarter, [2560, 2560], 1000, 320, Some(5)), 1.0);
        let at = |y: i32| s.material([100, y, 50]).unwrap();
        let soil: Vec<i32> = (5000..5240).filter(|&y| at(y) == Soil).collect();
        assert_eq!((soil.len(), soil[0], at(0), at(10239)), (20, 5110, Glass, Glass));
        assert_eq!(s.material([100, 0, 4000]), Some(Air));
        assert_eq!((s.material([-1, 0, 0]), s.material([0, 0, 5280])), (None, None));
    }
}
