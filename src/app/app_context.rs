use pd::sys::ffi::PlaydateAPI;
use pd::system::time::PDDateTime;
use pd::system::System;
use pd::{api, system};

#[derive(Clone)]
pub struct AppContext {
    delta_time: f32,
}

impl AppContext {
    pub(super) fn new() -> Self {
        Self { delta_time: 0.0 }
    }

    pub(super) fn before_update(&mut self) {
        let system = System::Default();
        self.delta_time = system.elapsed_time_secs();
        system.reset_elapsed_time();
        system.draw_fps(0, 0);
    }
}
