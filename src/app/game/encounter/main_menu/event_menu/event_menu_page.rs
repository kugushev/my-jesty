use crate::app::app_context::AppContext;
use crate::app::common::ui::buttons_list::{ButtonsAction, ButtonsList};
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{UI_MARGIN_X, UI_MARGIN_Y, UI_PADDING_Y};
use crate::app::common::v_screen::SCREEN_HEIGHT_I32;
use crate::app::game::encounter::main_menu::event_menu::{
    EVENT_MENU_DESCRIPTION_HEIGHT, EVENT_MENU_WIDTH,
};
use alloc::string::String;
use alloc::vec::Vec;
use pd::graphics::api::Cache;
use pd::graphics::Graphics;

pub(super) struct EventMenuPage {
    tb_description: TextBox,
    buttons_list: ButtonsList,
}

impl EventMenuPage {
    pub(super) fn new(text: &str, buttons: Vec<String>) -> Self {
        let tb_description = TextBox::new(EVENT_MENU_WIDTH, text);

        let buttons_list = {
            const BUTTONS_X: i32 = UI_MARGIN_X;
            const BUTTONS_Y: i32 = UI_MARGIN_Y + EVENT_MENU_DESCRIPTION_HEIGHT + UI_PADDING_Y * 2;
            ButtonsList::new(
                buttons,
                BUTTONS_X,
                BUTTONS_Y,
                EVENT_MENU_WIDTH,
                SCREEN_HEIGHT_I32 - BUTTONS_Y - UI_MARGIN_Y,
            )
        };

        Self {
            tb_description,
            buttons_list,
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) -> Option<usize> {
        self.tb_description.update(app_ctx);
        let buttons_action = self.buttons_list.update(app_ctx);
        if matches!(buttons_action, ButtonsAction::Clicked) {
            Some(self.buttons_list.index())
        } else {
            None
        }
    }

    pub(super) fn draw(&mut self, gfx: &mut Graphics<Cache>) {
        self.tb_description.draw_and_clean_topdown(
            UI_MARGIN_X,
            UI_MARGIN_Y,
            EVENT_MENU_DESCRIPTION_HEIGHT,
            gfx,
        );

        self.buttons_list.draw(gfx);
    }
}
