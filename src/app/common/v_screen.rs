use crate::app::common::map_spec::MapSpec;
use core::ffi::c_float;
use pd::controls;

pub struct VScreen {
    view_offset: f32,
    height: MapSpec,
}

const MAP_PADDING: f32 = 10.0;
pub const SCREEN_WIDTH: f32 = 400.0;
pub const SCREEN_HEIGHT: f32 = 240.0;

impl VScreen {
    pub fn new(height: MapSpec) -> Self {
        VScreen {
            view_offset: 0.0,
            height,
        }
    }

    pub(super) fn map_y(&self, v_y: f32) -> Option<c_float> {
        let end = self.height.end();
        let s0 = (end - self.view_offset) % end;
        let s1 = (s0 + SCREEN_HEIGHT) % end;

        let c0 = libm::fminf(end, s0 + SCREEN_HEIGHT);
        let c1 = libm::fmaxf(s1 - SCREEN_HEIGHT, self.height.start());
        
        if s0 <= v_y && v_y < c0 {
            Some(v_y - s0)
        }
        else if c1 <= v_y && v_y < s1 {
            Some(SCREEN_HEIGHT - (s1 - v_y))
        } 
        else { 
            None
        }
        
        

        // if s_y > self.height.end() {
        //     let delta = self.height.end() - s_y;
        //     s_y = self.height.start() + delta;
        // } else if s_y < self.height.start() {
        //     let delta = self.height.start() - s_y;
        //     s_y = self.height.end() - delta;
        // }
        // if s_y < 0.0 - MAP_PADDING || s_y >= SCREEN_HEIGHT + MAP_PADDING {
        //     None
        // } else {
        //     Some(s_y)
        // }
    }

    pub fn update(&mut self) {
        let crank = controls::peripherals::Crank::Cached();
        self.view_offset += crank.change();

        let start = self.height.start();
        let end = self.height.end();

        if self.view_offset < start {
            let delta = start - self.view_offset;
            println!(
                "Clip bottom, delta: {}, offset: {}",
                delta, self.view_offset
            );
            self.view_offset = end - delta;
        } else if self.view_offset >= end {
            let delta = self.view_offset - end;
            println!("Clip top, delta: {}, offset: {}", delta, self.view_offset);
            self.view_offset = start + delta;
        }
    }
}
