use crate::app::app_context::AppContext;
use crate::app::game::character::character_state::CharacterStateSummary;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::main_menu::{
    MENU_LINE_HEIGHT, MENU_MARGIN_X, MENU_MARGIN_Y, MENU_PADDING_Y,
};
use crate::utils::ThatIsFine;
use alloc::format;
use pd::graphics::color::Color;

pub(super) struct EnemyInfo {
    state: CharacterStateSummary,
}

impl EnemyInfo {
    pub(super) fn new(state: CharacterStateSummary) -> Self {
        Self { state }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, _game_ctx: &mut GameContext) {
        let state = self.state;
        app_ctx.gfx().defer(move |gfx| {
            gfx.clear(Color::WHITE.into());

            let class = format!("{:?}", state.class);
            gfx.draw_text(class, MENU_MARGIN_X, MENU_MARGIN_Y).fine();

            let hp = format!("HP: {}/{}", state.hp, state.class.max_hp());
            gfx.draw_text(
                hp,
                MENU_MARGIN_X,
                MENU_MARGIN_Y + MENU_PADDING_Y + MENU_LINE_HEIGHT,
            )
            .fine();
        });
    }
}
