use crate::app::app_context::AppContext;
use crate::app::app_state::AppStateIntent;
use crate::app::campaign::Campaign;
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{LineGen, UI_LINE_HEIGHT, UI_MARGIN_X, UI_PADDING_Y};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::utils::ThatIsFine;
use alloc::ffi::NulError;
use alloc::rc::Rc;
use core::cell::{Ref, RefCell};
use pd::graphics::api::Cache;
use pd::graphics::color::Color;
use pd::graphics::Graphics;

pub(super) struct Intro {
    campaign: Rc<Campaign>,
    tb_description: Rc<RefCell<TextBox>>,
}

const FOOTER_Y: i32 = SCREEN_HEIGHT_I32 - (UI_LINE_HEIGHT + UI_PADDING_Y);

impl Intro {
    pub(super) fn new(campaign: Campaign) -> Self {
        Self {
            tb_description: Rc::new(RefCell::new(TextBox::new(
                SCREEN_WIDTH_I32 - UI_MARGIN_X * 2,
                campaign.description,
            ))),
            campaign: Rc::new(campaign),
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) {
        let buttons_tracker = app_ctx.buttons_tracker();
        if buttons_tracker.a().pressed_this_frame() {
            app_ctx.open_scene(AppStateIntent::Game(Campaign::clone(&self.campaign)));
        } else if buttons_tracker.b().pressed_this_frame() {
            app_ctx.open_scene(AppStateIntent::Home);
        }

        self.tb_description.borrow_mut().update();

        let campaign = Rc::clone(&self.campaign);
        let tb_description = Rc::clone(&self.tb_description);
        app_ctx.gfx().defer(move |gfx| {
            Self::draw_ui(campaign, gfx, tb_description.borrow()).fine();
        });
    }

    fn draw_ui(
        campaign: Rc<Campaign>,
        gfx: &mut Graphics<Cache>,
        tb_description: Ref<TextBox>,
    ) -> Result<(), NulError> {
        let mut line_gen = LineGen::default();
        let caption_y = line_gen.next();
        line_gen.next();
        let name_y = line_gen.next();
        line_gen.next();
        let description_y = line_gen.next();

        Self::draw_description(gfx, tb_description, description_y);

        gfx.draw_text("START CAMPAIGN", UI_MARGIN_X, caption_y)?;
        gfx.draw_text(campaign.name, UI_MARGIN_X, name_y)?;

        gfx.draw_text("Ⓑ:back", 0, FOOTER_Y)?;
        let start_text = "start:Ⓐ";
        let start_text_width = gfx.get_text_width(start_text, None, 0)?;
        gfx.draw_text("start:Ⓐ", SCREEN_WIDTH_I32 - start_text_width, FOOTER_Y)?;

        Ok(())
    }

    fn draw_description(
        gfx: &mut Graphics<Cache>,
        tb_description: Ref<TextBox>,
        description_y: i32,
    ) {
        // Text Box overflows text, so we need to clean up extra
        tb_description.draw(UI_MARGIN_X, description_y, FOOTER_Y - description_y, gfx);
        gfx.fill_rect(0, 0, SCREEN_WIDTH_I32, description_y, Color::WHITE.into());
        gfx.fill_rect(
            0,
            FOOTER_Y,
            SCREEN_WIDTH_I32,
            SCREEN_WIDTH_I32 - FOOTER_Y,
            Color::WHITE.into(),
        );
    }
}
