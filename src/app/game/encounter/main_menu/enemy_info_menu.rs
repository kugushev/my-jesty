use crate::app::app_context::AppContext;
use crate::app::common::ui::{LineGen, UI_MARGIN_X};
use crate::app::game::core::character::character_state::CharacterStateSnapshot;
use crate::app::game::core::character::character_stats::CharacterStatsSnapshot;
use crate::app::game::encounter::main_menu::common::{draw_hp, draw_stats};
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::format;
use alloc::string::ToString;
use pd::graphics::color::Color;

pub(super) struct EnemyInfoMenu {
    state: CharacterStateSnapshot,
    stats: CharacterStatsSnapshot,
}

impl EnemyInfoMenu {
    pub(super) fn new(state: CharacterStateSnapshot, stats: CharacterStatsSnapshot) -> Self {
        Self { state, stats }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, _game_ctx: &mut GameContext) {
        let state = self.state;
        let stats = self.stats;
        app_ctx.gfx().defer(move |gfx| {
            gfx.clear(Color::WHITE.into());

            let mut line = LineGen::default();
            gfx.draw_text(state.class.to_string(), UI_MARGIN_X, line.next())
                .fine();
            gfx.draw_text(
                format!("Level: {}", stats.level.value()),
                UI_MARGIN_X,
                line.next(),
            )
            .fine();
            draw_hp(gfx, &mut line, state, stats);
            draw_stats(gfx, &mut line, stats);
        });
    }
}
