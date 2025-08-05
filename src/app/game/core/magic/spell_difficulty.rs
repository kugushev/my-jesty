use core::fmt::{Display, Formatter};

#[derive(Clone)]
pub struct SpellDifficulty(i32);

impl SpellDifficulty {
    pub fn new(required_power: i32) -> Self {
        Self(required_power)
    }

    pub fn required_power(&self) -> i32 {
        self.0
    }
}

impl Display for SpellDifficulty {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}