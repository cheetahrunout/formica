//! The engine (docs/FORMICA2-PLAN.md sections 3 and 5). Built in the order of its section 7;
//! so far steps 5.1 to 5.6: the world
//! and its edits, walking, the tick, the marks on surfaces, what an ant senses, and loose spoil.
//!
//! Rules that hold everywhere in this crate:
//! - Lengths that a rule sees are millimetres. Voxels stay inside `store`, `edit`, `settle`,
//!   `topo`, `flood` and `patch`.
//! - No hash map, nothing iterated in an order that memory decides (plan 3.7).
//! - Soil is counted in whole units, never measured (`units`).
#![deny(unsafe_code)] // allowed in `lanes` alone

pub mod dir;
pub mod draw;
pub mod edit;
pub mod field;
pub mod flood;
pub mod hash;
pub mod lanes;
pub mod marks;
pub mod near;
pub mod nest;
pub mod params;
pub mod patch;
pub mod random;
pub mod rest;
pub mod senses;
pub mod settle;
pub mod store;
pub mod topo;
pub mod units;
pub mod vec;
pub mod walk;
pub mod world;
