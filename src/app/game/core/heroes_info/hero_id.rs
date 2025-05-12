#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct HeroID(&'static str);

impl HeroID {
    pub fn new(id: &'static str) -> Self {
        Self(id)
    }

    pub fn name(&self) -> &'static str {
        self.0
    }
}
