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
    is_dead: bool,
    hitpoints: i32,
}

impl Enemy {
    pub(super) fn new(class: CharacterClass, start_position: Position) -> Self {
        let character = Character::new(class, start_position);
        Self {
            character,
            is_dead: false,
            hitpoints: 5,
        }
    }

    pub fn character(&self) -> &Character {
        &self.character
    }

    pub fn is_dead(&self) -> bool {
        // todo: run death animation
        self.is_dead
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

    pub(crate) fn apply_damage(&mut self) {
        self.hitpoints -= 1;
        if self.hitpoints <= 0 {
            self.is_dead = true;
        }
    }
}
