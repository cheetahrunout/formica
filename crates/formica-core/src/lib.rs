//! The engine (docs/FORMICA2-PLAN.md sections 3 and 5). Built in the order of its section 7;
//! so far step 5.1, the world and its edits.
//!
//! Rules that hold everywhere in this crate:
//! - Lengths that a rule sees are millimetres. Voxels stay inside `store`, `edit`, `topo`
//!   and `flood`.
//! - No hash map, nothing iterated in an order that memory decides (plan 3.7).
//! - Soil is counted in whole units, never measured (`units`).
#![forbid(unsafe_code)]

pub mod draw;
pub mod edit;
pub mod flood;
pub mod nest;
pub mod store;
pub mod topo;
pub mod units;
