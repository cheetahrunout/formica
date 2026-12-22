//! The engine as a WebAssembly module, one run to a module. `tools/check_wasm.sh` holds it
//! against the native build, hash by hash (gate 3.3).
use formica_core::{params::Params, random::*, units::Res, world::World};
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
/// Gate 3.2: the world of `gates_world`, and so many ticks of it, all awake or half at rest.
#[no_mangle]
pub extern "C" fn start_nest(per_mm: u32, ants: u32) {
    let res = Res::ALL.into_iter().find(|r| r.per_mm() == per_mm as i32).expect("1, 2 or 4 voxels to the mm");
    RUN.set(Some(nest_world(res, ants as usize, 1, 1, Params::default(), |_| {})));
}
#[no_mangle]
pub extern "C" fn run_nest(ticks: u32, half: u32) { with(|w| w.run(ticks as u64, 1, if half != 0 { &AtRandom::HALF } else { &AtRandom::AWAKE }, |_| {})); }
#[no_mangle]
pub extern "C" fn hash() -> u64 { with(|w| w.hash()) }
