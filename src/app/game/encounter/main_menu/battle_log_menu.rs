use crate::app::app_context::AppContext;
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{UI_MARGIN_X, UI_MARGIN_Y};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::encounter::encounter_context::EncounterContext;
use alloc::rc::Rc;
use alloc::string::String;
use core::cell::RefCell;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::{bitmap, BitmapDrawMode, BitmapDrawModeExt, BitmapFlip, BitmapFlipExt};

pub(super) struct BattleLogMenu {
    background: Rc<Bitmap<bitmap::api::Cache>>,
    tb_description: Rc<RefCell<TextBox>>,
}

impl BattleLogMenu {
    pub(super) fn new(enx_ctx: &EncounterContext) -> BattleLogMenu {
        let background =
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperHorizontal0")
                .expect("papyrusPaper");
        const DESCRIPTION_WIDTH: i32 = SCREEN_WIDTH_I32 - UI_MARGIN_X * 2;

        let mut text = String::new();
        for log in enx_ctx.logs().rev() {
            text.push('>');
            text.push_str(log);
            text.push('\n');
        }

        let tb_description = Rc::new(RefCell::new(TextBox::new(DESCRIPTION_WIDTH, &text)));
        Self {
            background: Rc::new(background),
            tb_description,
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) {
        self.tb_description.borrow_mut().update(app_ctx);

        let background = self.background.clone();
        let td_description = self.tb_description.clone();
        app_ctx.gfx().defer(move |gfx| {
            td_description.borrow_mut().draw_and_clean_topdown(
                UI_MARGIN_X,
                UI_MARGIN_Y,
                SCREEN_HEIGHT_I32 - UI_MARGIN_Y,
                gfx,
            );

            // draw background
            let previous = gfx.set_draw_mode(BitmapDrawMode::WhiteTransparent);
            gfx.draw(background.as_ref(), 0, 0, BitmapFlip::Unflipped);
            let _ = gfx.set_draw_mode(previous);
        });
    }
}
