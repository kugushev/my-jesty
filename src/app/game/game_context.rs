use crate::app::game::character::character_animations_registry::CharacterAnimationsRegistry;

#[derive(Default)]
pub struct GameContext {
    character_animations_registry: CharacterAnimationsRegistry
}

impl GameContext {
    pub fn character_animations_registry(&mut self) -> &mut CharacterAnimationsRegistry {
        &mut self.character_animations_registry
    }
}
