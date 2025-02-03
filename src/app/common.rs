pub mod map_spec;
pub mod position;
pub mod sprites_cache;
pub mod v_screen;
pub mod v_sprite;

use crate::app::common::v_screen::{VScreen, SCREEN_HEIGHT};
use core::ffi::c_float;

pub trait FloatEqEpsilon {
    fn eq_eps(self, other: f32) -> bool;
}

impl FloatEqEpsilon for c_float {
    fn eq_eps(self, other: f32) -> bool {
        let delta = libm::fabsf(self - other);
        const EPSILON: f32 = 1e-5;
        delta < EPSILON
    }
}
