use crate::app::app_context::AppContext;
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{draw_navigation_tips, LineGen, UI_MARGIN_X, UI_MARGIN_Y};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::event::Event;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::heroes::Heroes;
use crate::utils::ThatIsFine;
use alloc::rc::Rc;
use core::cell::RefCell;
use pd::graphics::color::Color;

pub(super) struct EventMenu {
    event: Event,
    tb_description: Rc<RefCell<TextBox>>,
}

const DESCRIPTION_HEIGHT: i32 = SCREEN_HEIGHT_I32 / 2;

impl EventMenu {
    pub(super) fn new(event: Event) -> Self {
        let description = TextBox::new(SCREEN_WIDTH_I32 - UI_MARGIN_X * 2, &event.description);
        Self {
            event,
            tb_description: Rc::new(RefCell::new(description)),
        }
    }

    pub(super) fn update(
        &mut self,
        player_squad: &mut Heroes,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        self.tb_description.borrow_mut().update(app_ctx);

        let description = self.tb_description.clone();
        app_ctx.gfx().defer(move |gfx| {
            gfx.clear(Color::WHITE.into());

            description.borrow().draw_and_clean_topdown(
                UI_MARGIN_X,
                UI_MARGIN_Y,
                DESCRIPTION_HEIGHT,
                gfx,
            );

            draw_navigation_tips(gfx, true).fine();
        });
    }
}
