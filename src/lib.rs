#![no_std]
// #![feature(const_alloc_layout)]

extern crate alloc;
#[macro_use]
extern crate playdate as pd;
pub mod app;
mod utils;

use app::App;
use core::ptr::NonNull;
use pd::sys::ffi::*;
use pd::sys::EventLoopCtrl;
use pd::system::event::*;

/// Entry point
#[unsafe(no_mangle)]
pub fn event_handler(
    _api: NonNull<PlaydateAPI>,
    event: SystemEvent,
    _sim_key_code: u32,
) -> EventLoopCtrl {
    // Unsafe static storage for our state.
    // Usually it's safe because there's only one thread.
    pub static mut APP: Option<App> = None;
    if unsafe { APP.is_none() } {
        let state = App::new();
        unsafe { APP = Some(state) }
    }

    // Call state.event
    unsafe { APP.as_mut().expect("impossible") }.event(event);
    
    EventLoopCtrl::Continue
}

// Needed for debug build, absolutely optional
ll_symbols!();
