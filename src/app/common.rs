pub mod lazy_bitmap;
pub mod map_spec;
pub mod position;
pub mod sprites_cache;
pub mod v_screen;
pub mod v_sprite;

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
