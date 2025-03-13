use crate::app::app_context::AppContext;
use crate::app::game::character::character_state::CharacterStateSummary;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::heroes::hero::hero_id::HeroID;
use crate::app::game::mission::heroes::Heroes;
use crate::utils::ThatIsFine;
use alloc::format;
use pd::graphics::color::Color;
use crate::app::game::mission::main_menu::{MENU_LINE_HEIGHT, MENU_MARGIN_X, MENU_MARGIN_Y, MENU_PADDING_Y};

pub(super) struct HeroInfo {
    hero_id: HeroID,
    state: CharacterStateSummary,
}

impl HeroInfo {
    pub(super) fn new(hero_id: HeroID, state: CharacterStateSummary) -> HeroInfo {
        Self { hero_id, state }
    }

    pub(super) fn update(
        &mut self,
        _player_squad: &mut Heroes,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) {
        let id = self.hero_id;
        let state = self.state;
        app_ctx.gfx().defer(move |gfx| {
            gfx.clear(Color::WHITE.into());

            gfx.draw_text(id.id(), MENU_MARGIN_X, MENU_MARGIN_Y).fine();

            let hp = format!("HP: {}/{}", state.hp, state.class.max_hp());
            gfx.draw_text(hp, MENU_MARGIN_X, MENU_MARGIN_Y + MENU_PADDING_Y + MENU_LINE_HEIGHT)
                .fine();
        });
    }
}
