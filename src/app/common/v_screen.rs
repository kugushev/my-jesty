use core::ffi::c_float;
use pd::controls;

#[derive(Default)]
pub struct VScreen {
    view_offset: f32,
}

const MAP_PADDING: f32 = -50.0;
const SCREEN_HEIGHT: f32 = 240.0;

impl VScreen {
    pub(super) fn map_y(&self, v_y: f32) -> Option<c_float> {
        let s_y = v_y + self.view_offset;
        if s_y < 0.0 - MAP_PADDING || s_y >= SCREEN_HEIGHT + MAP_PADDING {
            None
        } else {
            Some(s_y)
        }
    }

    pub fn update(&mut self) {
        let crank = controls::peripherals::Crank::Cached();
        self.view_offset += crank.change();
    }
}
