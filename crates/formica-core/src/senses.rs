//! What an ant can sense (spec 16 steps 16 to 21; plan 3.6). A program is handed this and
//! nothing else about the world. Every sense has a reach; asking for more ends the run (step 19).
//! Nothing is worked out before it is asked for.
use crate::field::Field;
use crate::marks::Mark;
use crate::patch::*;
use crate::store::Held;
use crate::units::*;
use crate::vec::*;
use crate::walk::*;
use crate::world::*;

pub struct Senses<'a> { pub(crate) w: &'a World, pub(crate) me: &'a Ant, pub(crate) touch: &'a [u32], pub(crate) looks: bool }

#[track_caller]
fn within(what: &str, asked: f64, most: f64) { assert!(asked <= most, "{what}: {asked} mm asked, and it reaches {most} mm"); }

impl Senses<'_> {
    /// Who is in contact with her, by id (step 17). When this changes while she stays, she is
    /// asked for her rates again. Should a rate ever read more of a nestmate than that she is
    /// there, a change of that must wake her too.
    pub fn touching(&self) -> &[u32] { self.touch }
    /// What ground is in contact with her head bead (step 17), in ledger units, from the voxels.
    pub fn ground(&self) -> Held {
        let (s, p) = (&self.w.store, self.me.pose.head.at);
        let mm = s.shape.res.mm() as f32;
        let reach = self.w.body().r + self.w.params.contact_gap as f32;
        let [lo, hi] = [-reach, reach].map(|d| p.map(|x| ((x + d) / mm).floor() as i32));
        let mut all = Held::NONE;
        for z in lo[2]..=hi[2] { for y in lo[1]..=hi[1] { for x in lo[0]..=hi[0] {
            let d = sub([x, y, z].map(|c| (c as f32 + 0.5) * mm), p);
            if dot(d, d) > reach * reach || !s.shape.holds([x, y, z]) { continue; }
            let h = s.held([x, y, z]);
            (all.soil, all.spoil, all.fill) = (all.soil + h.soil, all.spoil + h.spoil, all.fill + h.fill);
        }}}
        all
    }
    /// How many pellets of loose spoil touch her head bead (spec 17 step 3): their bare surface
    /// alone, so not what is buried.
    pub fn pellets(&self) -> f32 {
        let p = &self.w.params;
        let face = libm::pow(PELLET as f64 / UNITS_PER_MM3 as f64 * p.spoil_bulk, 2.0 / 3.0) as f32;
        self.w.field.pellets(&self.w.store, self.me.pose.head.at, self.w.body().r + p.contact_gap as f32, face).min(p.pellet_touch_max as f32)
    }
    /// Which way her head points against gravity: 1 straight up, -1 straight down.
    pub fn climb(&self) -> f32 { self.me.pose.middle.way[2] }
    /// What her antennae reach: left, straight ahead, right (step 16). Walked once, then read
    /// for as many marks as she likes.
    pub fn antennae(&self, reach: f64) -> Antennae<'_> {
        within("antennae", reach, self.w.params.sens_d);
        Antennae { w: self.w, at: self.w.field.antennae(self.w.body(), &self.me.pose, reach as f32, self.w.params.sens_a as f32) }
    }
    /// The density of a mark under her body: the mean under her three beads.
    pub fn underfoot(&self, m: Mark) -> f32 {
        let p = &self.me.pose;
        [p.middle, p.head, p.gaster].iter().map(|s| self.w.read(s, m)).sum::<f32>() / 3.0
    }
    /// Is the way ahead full (step 18)? Others with their middle within reach of her head, in
    /// front of it and in the same open space, for each mm2 of surface there.
    pub fn is_full_ahead(&self, reach: f64) -> bool {
        within("the way ahead", reach, self.w.params.ahead_r);
        let head = self.me.pose.head;
        let mut others = vec![];
        self.w.who.around(head.at, reach as f32, |o| if o.id != self.me.id && dot(sub(o.at, head.at), head.way) > 0.0 { others.push(o.at); });
        !others.is_empty() && self.w.field.crowd_ahead(&head, reach as f32, &others) as f64 >= self.w.params.ahead_full
    }
    /// Does she sense open sky (step 20; spec 18 D)? As it was when she last looked about her.
    pub fn is_under_sky(&self) -> bool { self.me.sky }
    /// Does she look about her in this tick (step 19a)?
    pub fn looks(&self) -> bool { self.looks }
    /// The passages that leave the patch around her (step 21), in turn order about her up. The
    /// first is the one she came by: the nearest to straight behind her. Only when she looks.
    pub fn passages(&self, reach: f64) -> Vec<Passage> {
        within("passages", reach, self.w.params.junction_r);
        assert!(self.looks, "she does not look about her in this tick");
        self.w.field.passages(self.w.body(), &self.me.pose.middle, reach as f32, self.w.params.choice_level_angle)
    }
}
pub struct Antennae<'a> { w: &'a World, at: [Stand; 3] }
impl Antennae<'_> { pub fn read(&self, m: Mark) -> [f32; 3] { self.at.map(|s| self.w.read(&s, m)) } }

/// The rays along which she looks for sky.
pub struct Sky { ways: [P; RAYS] }
/// Each stands for the same share of the hemisphere about world up.
pub const RAYS: usize = 32;
impl Default for Sky {
    fn default() -> Sky {
        // Points on a spiral that divide the area evenly.
        Sky { ways: std::array::from_fn(|i| {
            let (i, z) = (i as f64, (i as f64 + 0.5) / RAYS as f64);
            let (r, a) = ((1.0 - z * z).sqrt(), i * std::f64::consts::PI * (3.0 - 5f64.sqrt()));
            [(r * libm::cos(a)) as f32, (r * libm::sin(a)) as f32, z as f32]
        }) }
    }
}
impl Sky {
    /// How many rays go `height` mm and meet no solid voxel. All go on side by side, so those
    /// that are soon stopped are stopped first; it ends as soon as more than `most` are clear or
    /// that can no longer be, and then the number is only good for that.
    fn clear(&self, f: &Field, p: P, height: f32, most: u32) -> u32 {
        let mm = f.shape.res.mm() as f32;
        // Where each may stop: at `height`, or where it is above everything solid.
        let up = f.top() - p[2];
        let end = self.ways.map(|w| { let x = up / w[2]; if x < height { x } else { height } });
        // From the middle of a voxel to its corner; and never less than this, so a ray can cut
        // off no more than the corner of a voxel.
        let (corner, least) = (0.87 * mm, 0.7 * mm);
        // All set out from the same voxel.
        let first = f.room(p) - corner;
        let (mut t, mut going) = ([if first > least { first } else { least }; RAYS], !0u32);
        let (mut clear, mut stopped) = (0, 0);
        while going != 0 {
            let mut left = going;
            while left != 0 {
                let i = left.trailing_zeros() as usize;
                left &= left - 1;
                let room = f.room(madd(p, self.ways[i], t[i]));
                if room < 0.0 { stopped += 1; going &= !(1 << i); continue; }
                let on = room - corner;
                t[i] += if on > least { on } else { least };
                if t[i] >= end[i] { clear += 1; going &= !(1 << i); }
            }
            if clear > most || stopped >= RAYS as u32 - most { break; }
        }
        clear
    }
    /// The share of the hemisphere about world up in which nothing solid lies within `height`.
    pub fn share(&self, f: &Field, p: P, height: f32) -> f32 {
        // Neither can end it early.
        (0..RAYS as u32).find(|most| self.clear(f, p, height, *most) <= *most).unwrap_or(RAYS as u32) as f32 / RAYS as f32
    }
    /// Is it more than `share`?
    pub fn is_open(&self, f: &Field, p: P, height: f32, share: f64) -> bool {
        let most = (share * RAYS as f64).floor() as u32;
        self.clear(f, p, height, most) > most
    }
}
