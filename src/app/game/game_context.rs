use crate::app::game::character::character_animations_registry::CharacterAnimationsRegistry;
use crate::app::game::character::character_view::character_view_registry::CharacterViewRegistry;

#[derive(Default)]
pub struct GameContext {
    character_view_registry: CharacterViewRegistry,
    id_counter: i32,
}

impl GameContext {
    pub fn character_view_registry(&mut self) -> &mut CharacterViewRegistry {
        &mut self.character_view_registry
    }

    pub fn next_id(&mut self) -> i32 {
        self.id_counter += 1;
        self.id_counter
    }
}
