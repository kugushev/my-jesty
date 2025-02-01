use crate::app::app_context::AppContext;
use crate::app::common::Position;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::character::Character;
use crate::app::game::game_context::GameContext;
use alloc::vec;
use alloc::vec::Vec;
use core::ffi::c_float;
use crate::app::common::v_screen::VScreen;

pub(super) struct PlayerSquad {
    characters: Vec<Character>,
}

impl PlayerSquad {
    pub(super) fn new(app_ctx: &mut AppContext, _game_ctx: &mut GameContext) -> Self {
        const MAP_PADDING: i32 = 10;
        const MAP_WIDTH: i32 = 400;
        const MAP_HEIGHT: i32 = 240 * 100;
        const POI_COUNT: usize = 600;

        let mut characters = vec![];
        for _ in 0..POI_COUNT {
            let rand_x = app_ctx.random().next();
            let rand_y = app_ctx.random().next();

            let x = ((rand_x % (MAP_WIDTH - (MAP_PADDING * 2))) + MAP_PADDING) as c_float;
            let y = (((rand_y % (MAP_HEIGHT - (MAP_PADDING * 2))) + MAP_PADDING) - MAP_HEIGHT / 2)
                as c_float;

            let c = Character::new(CharacterClass::Rogue, Position { x, y });
            characters.push(c);
        }

        Self { characters }
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        for character in &mut self.characters {
            character.update(v_screen, app_ctx, game_ctx)
        }
    }
}
