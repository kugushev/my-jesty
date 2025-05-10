use crate::app::app_context::AppContext;
use crate::app::common::v_screen::{VScreen, SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::core::heroes_info::hero_skill::HeroSkill;
use crate::app::game::encounter::constants::{UI_HEROES_FOOTER_HEIGHT, UI_MAGIC_FOOTER_HEIGHT};
use crate::app::game::encounter::cursor::PlayerCursor;
use crate::app::game::encounter::map::Map;
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::format;
use alloc::rc::Rc;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt};

pub struct Player {
    mana: f32,
    footer_bitmap: Rc<Bitmap<bitmap::api::Cache>>,
}

impl Default for Player {
    fn default() -> Self {
        let footer =
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperClipped")
                .expect("papyrusPaperClipped");

        Self {
            mana: 0.0,
            footer_bitmap: Rc::new(footer),
        }
    }
}

impl Player {
    pub fn mana(&self) -> i32 {
        self.mana as i32
    }

    pub fn consume_mana(&mut self, amount: i32) {
        self.mana -= amount as f32;
    }

    pub fn restore_mana(&mut self, _skill: HeroSkill) {
        self.mana += 0.1;
    }

    pub(super) fn update(
        &mut self,
        _map: &mut Map,
        _cursor: &PlayerCursor,
        _v_screen: &VScreen,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) {
        self.handle_income(app_ctx);
        self.draw_ui(app_ctx);
    }

    fn handle_income(&mut self, app_ctx: &mut AppContext) {
        const INCOME: f32 = 0.1;
        self.mana += app_ctx.delta_time() * INCOME;
    }

    fn draw_ui(&mut self, app_ctx: &mut AppContext) {
        let mana = self.mana();
        let progress = self.mana - mana as f32;
        let footer = self.footer_bitmap.clone();
        app_ctx.gfx().defer(move |gfx| {
            const WIDTH: i32 = SCREEN_WIDTH_I32;
            const HEIGHT: i32 = UI_MAGIC_FOOTER_HEIGHT;
            const Y: i32 = SCREEN_HEIGHT_I32 - HEIGHT - UI_HEROES_FOOTER_HEIGHT;

            gfx.draw(footer.as_ref(), 0, Y, BitmapFlip::Unflipped);

            let progress_x = WIDTH as f32 * progress;
            const HP_BAR_WIDTH: i32 = 1;
            let progress_y = Y + HEIGHT - HP_BAR_WIDTH;
            gfx.draw_line(
                0,
                progress_y,
                progress_x as i32,
                progress_y,
                HP_BAR_WIDTH,
                Color::BLACK.into(),
            );

            let mana_ui = format!("Ⓑ: Cast {} of '{}'", mana, "Conjure Health Potion");
            gfx.draw_text(mana_ui, 48, Y + 20).fine();
        });
    }
}
