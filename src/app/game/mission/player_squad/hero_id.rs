use crate::app::game::game_context::GameContext;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct HeroID(&'static str);

impl HeroID {
    pub fn new(id: &'static str) -> Self {
        Self(id)
    }

    pub fn id(&self) -> &'static str {
        self.0
    }
}
