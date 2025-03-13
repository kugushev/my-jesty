use crate::app::app_context::AppContext;
use crate::app::common::v_screen::{VScreen, SCREEN_HEIGHT_I32};
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::cursor::PlayerCursor;
use crate::app::game::mission::heroes::hero::hero_skill::HeroSkill;
use crate::app::game::mission::map::Map;
use crate::utils::ThatIsFine;
use alloc::format;
use pd::graphics::color::Color;
use crate::app::game::mission::constants::UI_FOOTER_HEIGHT;

#[derive(Default)]
pub struct Player {
    mana: f32,
}

impl Player {
    pub fn mana(&self) -> i32 {
        self.mana as i32
    }

    pub fn restore_mana(&mut self, _skill: HeroSkill) {
        self.mana += 1.0;
    }

    pub(super) fn update(
        &mut self,
        map: &mut Map,
        cursor: &PlayerCursor,
        _v_screen: &VScreen,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) {
        self.handle_income(app_ctx);

        const MANA_DROP_COST: f32 = 1.0;
        if app_ctx.buttons_tracker().b().pressed_this_frame() && self.mana > 1.0 {
            self.mana -= MANA_DROP_COST;
            map.mana_drops_mut().drop(cursor.position())
        }

        self.draw_ui(app_ctx);
    }

    fn handle_income(&mut self, app_ctx: &mut AppContext) {
        const INCOME: f32 = 0.1;
        self.mana += app_ctx.delta_time() * INCOME;
    }

    fn draw_ui(&mut self, app_ctx: &mut AppContext) {
        let mana = self.mana();
        let progress = self.mana - mana as f32;
        app_ctx.gfx().defer(move |gfx| {
            const WIDTH: i32 = 64;
            const HEIGHT: i32 = UI_FOOTER_HEIGHT;
            gfx.fill_rect(
                0,
                SCREEN_HEIGHT_I32 - HEIGHT,
                WIDTH,
                HEIGHT,
                Color::WHITE.into(),
            );

            let progress_x = WIDTH as f32 * progress;
            let progress_y = SCREEN_HEIGHT_I32 - HEIGHT;
            gfx.draw_line(
                0,
                progress_y,
                progress_x as i32,
                progress_y,
                2,
                Color::BLACK.into(),
            );

            let mana_ui = format!("Mana: {}", mana);
            gfx.draw_text(mana_ui, 4, SCREEN_HEIGHT_I32 - HEIGHT + 2)
                .fine();
        });
    }
}
