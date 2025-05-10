use crate::app::common::map_spec::MapSpec;
use crate::app::common::{max, min};
use core::ffi::{c_float, c_int};
use pd::controls;

pub struct VScreen {
    view_offset: f32,
    map_spec: MapSpec,
}
pub const MAP_PADDING: i32 = 10;
pub const MAP_PADDING_F32: f32 = 10.0;
pub const SCREEN_WIDTH: f32 = 400.0;
pub const SCREEN_WIDTH_I32: i32 = 400;
pub const SCREEN_WIDTH_CLIPPED: f32 = 400.0 - 64.0;
pub const SCREEN_WIDTH_CLIPPED_I32: i32 = 400 - 64;
pub const SCREEN_HEIGHT: f32 = 240.0;
pub const SCREEN_HEIGHT_I32: i32 = 240;
const SCREEN_HEIGHT_FOR_CLIPPING: f32 = SCREEN_HEIGHT;

impl VScreen {
    pub fn new(height: MapSpec) -> Self {
        VScreen {
            view_offset: 0.0,
            map_spec: height,
        }
    }

    pub fn map_y_to_screen(&self, v_y: f32) -> Option<c_float> {
        let end = self.map_spec.end();
        let s0 = (end - self.view_offset) % end;
        let s1 = (s0 + SCREEN_HEIGHT_FOR_CLIPPING) % end;

        let c0 = min(end, s0 + SCREEN_HEIGHT_FOR_CLIPPING);
        let c1 = max(s1 - SCREEN_HEIGHT_FOR_CLIPPING, self.map_spec.start());

        const CLIP_ALIGNMENT: f32 = 64.0;

        let screen_y = if s0 - 256.0 <= v_y && v_y < c0 {
            Some(v_y - s0)
        } else if c1 - 256.0 <= v_y && v_y < s1 {
            Some(SCREEN_HEIGHT_FOR_CLIPPING - (s1 - v_y))
        } else {
            None
        }?;
        // if screen_y < 72.0 - CLIP_ALIGNMENT {
        //     None
        // } else
        if screen_y > SCREEN_HEIGHT - 80.0 + CLIP_ALIGNMENT {
            None
        } else {
            Some(screen_y)
        }
    }

    pub fn screen_y_to_map(&self, s_y: c_int) -> f32 {
        (s_y as f32 - self.view_offset) % self.map_spec.end()
    }

    pub fn map_spec(&self) -> MapSpec {
        self.map_spec
    }

    pub fn update(&mut self) {
        let crank = controls::peripherals::Crank::Cached();
        self.view_offset += crank.change();

        let start = self.map_spec.start();
        let end = self.map_spec.end();

        if self.view_offset < start {
            let delta = start - self.view_offset;
            self.view_offset = end - delta;
        } else if self.view_offset >= end {
            let delta = self.view_offset - end;
            self.view_offset = start + delta;
        }
    }
}
