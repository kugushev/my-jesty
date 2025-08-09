pub mod popup;

use crate::app::app_context::AppContext;
use crate::app::common::v_screen::VScreen;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::popups::popup::Popup;
use crate::utils::ThatIsFine;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cell::RefCell;
use pd::graphics::api::Cache;
use pd::graphics::color::Color;
use pd::graphics::Graphics;

#[derive(Default)]
pub struct Popups {
    pub popups: Rc<RefCell<Vec<PopupImpl>>>,
}

struct PopupImpl {
    popup: Popup,
    len: i32,
    ttl: f32,
}

impl Popups {
    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        enc_ctx: &mut EncounterContext,
    ) {
        self.process_new(enc_ctx);
        self.advance_and_remove(app_ctx);

        let popups = self.popups.clone();
        let v_screen_clone = v_screen.clone();
        app_ctx.gfx().defer(|gfx| {
            Self::draw_popups(v_screen_clone, popups, gfx);
        })
    }

    fn process_new(&mut self, enc_ctx: &mut EncounterContext) {
        let new_popups = enc_ctx.take_popups();
        if let Some(new_popups) = new_popups {
            let gfx = Graphics::Cached();
            for new_popup in new_popups {
                const POPUPS_LIFETIME_SEC: f32 = 0.5;
                const FALLBACK_LEN: i32 = 32;

                let len = gfx.get_text_width(new_popup.text().clone(), None, 0);
                let len = len.unwrap_or_else(|_| FALLBACK_LEN);
                self.popups.borrow_mut().push(PopupImpl {
                    popup: new_popup,
                    len,
                    ttl: POPUPS_LIFETIME_SEC,
                })
            }
        }
    }

    fn advance_and_remove(&mut self, app_ctx: &mut AppContext) {
        let mut popups = self.popups.borrow_mut();
        for popup in &mut popups.iter_mut() {
            popup.ttl -= app_ctx.delta_time();
        }
        popups.retain(|popup| popup.ttl > 0.0);
    }

    fn draw_popups(
        v_screen_clone: VScreen,
        popups: Rc<RefCell<Vec<PopupImpl>>>,
        gfx: &mut Graphics<Cache>,
    ) {
        for popup in popups.borrow().iter() {
            let position = popup.popup.position();
            let screen_y = v_screen_clone.map_y_to_screen(position.y());
            if let Some(screen_y) = screen_y {
                const POPUP_HEIGHT: i32 = 18;
                const POPUP_MARGIN_X: i32 = 2;
                let y = screen_y as i32 - POPUP_HEIGHT / 2;
                let x = position.x() as i32 - popup.len / 2;
                gfx.fill_rect(
                    x - POPUP_MARGIN_X,
                    y,
                    popup.len + POPUP_MARGIN_X * 2,
                    POPUP_HEIGHT,
                    Color::WHITE.into(),
                );
                gfx.draw_rect(
                    x - POPUP_MARGIN_X,
                    y,
                    popup.len + POPUP_MARGIN_X * 2,
                    POPUP_HEIGHT,
                    Color::BLACK.into(),
                );
                gfx.draw_text(popup.popup.text(), x, y).fine();
            }
        }
    }
}
