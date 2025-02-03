use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::character::Character;
use crate::app::game::game_context::GameContext;
use alloc::vec;
use alloc::vec::Vec;
use core::ffi::c_float;

pub(super) struct PlayerSquad {
    characters: Vec<Character>,
}

impl PlayerSquad {
    pub(super) fn new(
        height_screens: MapSpec,
        _app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) -> Self {
        const POI_COUNT: usize = 19;

        let mut characters = vec![];
        let mut x = 20f32;
        let mut y = 0f32;
        for _ in 0..POI_COUNT {
            // let rand_x = app_ctx.random().next();
            // let rand_y = app_ctx.random().next();

            // let x = ((rand_x % (MAP_WIDTH - (MAP_PADDING * 2))) + MAP_PADDING) as c_float;
            // let y = (((rand_y % (MAP_HEIGHT - (MAP_PADDING * 2))) + MAP_PADDING) - MAP_HEIGHT / 2)
            //     as c_float;

            let c = Character::new(CharacterClass::Rogue, Position::new(x, y, height_screens));
            x += 20f32;
            y += 25f32;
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
