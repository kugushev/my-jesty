mod player_squad;
mod region;

use crate::app::app_context::AppContext;
use crate::app::game::encounter::player_squad::PlayerSquad;
use crate::app::game::encounter::region::Region;
use crate::app::game::game_context::GameContext;
use core::ffi::c_float;
use pd::controls;
use pd::graphics::{
    BitmapDrawModeExt, BitmapFlipExt, Graphics,
};
use pd::sprite::update_and_draw_sprites;

pub struct Encounter {
    region: Region,
    player_squad: PlayerSquad,
    view_offset: c_float,
}

impl Encounter {
    pub(super) fn new(app_ctx: &mut AppContext, game_ctx: &mut GameContext) -> Self {
        let region = Region::new(app_ctx);

        Self {
            region,
            player_squad: PlayerSquad::new(app_ctx, game_ctx),
            view_offset: 0.0,
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        let crank = controls::peripherals::Crank::Cached();
        self.view_offset += crank.change();
        // if self.view_offset < 0.0 {
        //     self.view_offset = 0.0
        // }

        let gfx = Graphics::Cached();
        let offset = libm::floorf(self.view_offset);
        gfx.set_draw_offset(0, offset as i32);

        // todo: self.region.update(app_ctx, game_ctx);
        self.player_squad.update(self.view_offset, app_ctx, game_ctx);

        update_and_draw_sprites();
    }
}
