pub mod lazy_bitmap;
pub mod map_spec;
pub mod position;
pub mod sprites_cache;
pub mod v_screen;
pub mod v_sprite;
pub mod math_ex;
pub mod ui;
pub mod io;
pub mod cooldown;

use core::ffi::c_float;
use micromath::F32Ext;

pub trait FloatEqEpsilon {
    fn eq_eps(self, other: f32) -> bool;
}

impl FloatEqEpsilon for c_float {
    fn eq_eps(self, other: f32) -> bool {
        let delta = (self - other).abs();
        const EPSILON: f32 = 1e-5;
        delta < EPSILON
    }
}

pub fn min(a: f32, b: f32) -> f32 {
    if a < b {
        a
    } else {
        b
    }
}

pub fn max(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}