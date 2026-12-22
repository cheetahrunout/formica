//! The engine as a WebAssembly module, one run to a module. `tools/check_wasm.sh` holds it
//! against the native build, hash by hash (gate 3.3).
use formica_core::{random::*, units::Res, world::World};
use std::cell::RefCell;

thread_local! { static RUN: RefCell<Option<World>> = const { RefCell::new(None) }; }
fn with<R>(f: impl FnOnce(&mut World) -> R) -> R { RUN.with_borrow_mut(|w| f(w.as_mut().expect("no run was started"))) }

#[no_mangle]
pub extern "C" fn start(per_mm: u32, ants: u32, seed: u32) {
    let res = Res::ALL.into_iter().find(|r| r.per_mm() == per_mm as i32).expect("1, 2 or 4 voxels to the mm");
    RUN.set(Some(small_world(res, ants, seed as u64, 1)));
}
#[no_mangle]
pub extern "C" fn run(ticks: u32) { with(|w| w.run(ticks as u64, 1, &AtRandom::default(), |_| {})); }
#[no_mangle]
pub extern "C" fn hash() -> u64 { with(|w| w.hash()) }
