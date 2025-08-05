use crate::app::app_context::AppContext;
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{UI_MARGIN_X, UI_MARGIN_Y};
use crate::app::common::v_screen::SCREEN_HEIGHT_I32;
use crate::app::game::core::magic::narrative_spell::SpellActionResult;
use crate::app::game::encounter::main_menu::narrative_cast_menu::CAST_MENU_WIDTH;
use alloc::format;
use alloc::string::ToString;
use pd::graphics::api::Cache;
use pd::graphics::Graphics;

pub(super) struct CastMenuResults {
    tb_description: TextBox,
}

impl CastMenuResults {
    pub(crate) fn new(result: Option<&SpellActionResult>) -> Self {
        let text = match result {
            None => "Skill failed. Nothing happened.".to_string(),
            Some(r) => {
                let mut txt = format!("{}\n", r.caption);
                for effect in &r.effects {
                    // todo: make it more effective
                    txt = format!("{txt}\n{effect}");
                }
                txt
            }
        };
        let tb_description = TextBox::new(CAST_MENU_WIDTH, &text);

        Self { tb_description }
    }

    pub(crate) fn update(&mut self, app_ctx: &mut AppContext) -> bool {
        self.tb_description.update(app_ctx);

        app_ctx.buttons_tracker().a().pressed_this_frame()
            || app_ctx.buttons_tracker().b().pressed_this_frame()
    }

    pub(crate) fn draw(&self, gfx: &mut Graphics<Cache>) {
        self.tb_description.draw_and_clean_topdown(
            UI_MARGIN_X,
            UI_MARGIN_Y,
            SCREEN_HEIGHT_I32 - UI_MARGIN_Y * 2,
            gfx,
        );
    }
}
