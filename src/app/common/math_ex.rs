use core::ops::Mul;
use micromath::vector::{F32x2, Vector};

pub trait VectorEx {
    fn normalized(self) -> Self;
}

impl VectorEx for F32x2 {
    fn normalized(self) -> Self {
        self.mul(1.0 / self.magnitude())
    }
}
