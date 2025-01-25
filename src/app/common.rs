use core::ffi::c_float;

#[derive(Copy, Clone, Debug)]
pub struct Position {
    pub x: c_float,
    pub y: c_float,
}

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
