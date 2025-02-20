use crate::app::app_context::AppContext;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::character::character_task::CharacterTask;
use crate::app::game::character::Character;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::player_squad::PlayerSquad;

pub struct Enemy {
    character: Character,
}

impl Enemy {
    pub(super) fn new(class: CharacterClass, start_position: Position) -> Self {
        let character = Character::new(class, start_position);
        Self { character }
    }

    pub fn character(&mut self) -> &mut Character {
        &mut self.character
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        player_squad: &mut PlayerSquad,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        // todo: handle reaction to heroes, random walk, etc.

        self.character.update(v_screen, app_ctx, game_ctx);
    }
}
