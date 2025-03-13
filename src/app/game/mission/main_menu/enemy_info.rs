use crate::app::app_context::AppContext;
use crate::app::game::character::character_state::CharacterStateSnapshot;
use crate::app::game::character::character_stats::CharacterStatsSnapshot;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::main_menu::common::{draw_hp, draw_stats};
use crate::app::game::mission::main_menu::{
    MENU_LINE_HEIGHT, MENU_MARGIN_X, MENU_MARGIN_Y, MENU_PADDING_Y,
};
use crate::utils::ThatIsFine;
use alloc::format;
use pd::graphics::color::Color;

pub(super) struct EnemyInfo {
    state: CharacterStateSnapshot,
    stats: CharacterStatsSnapshot,
}

impl EnemyInfo {
    pub(super) fn new(state: CharacterStateSnapshot, stats: CharacterStatsSnapshot) -> Self {
        Self { state, stats }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, _game_ctx: &mut GameContext) {
        let state = self.state;
        let stats = self.stats;
        app_ctx.gfx().defer(move |gfx| {
            gfx.clear(Color::WHITE.into());

            let class = format!("{:?}", state.class);
            gfx.draw_text(class, MENU_MARGIN_X, MENU_MARGIN_Y).fine();

            draw_hp(gfx, MENU_LINE_HEIGHT, state, stats);
            draw_stats(gfx, MENU_LINE_HEIGHT * 3, stats);
        });
    }
}
