use crate::app::app_context::AppContext;
use crate::app::app_state::AppStateIntent;
use crate::app::campaign::Campaign;
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{
    draw_navigation_tips, LineGen, UI_FOOTER_Y, UI_MARGIN_X, UI_MARGIN_Y,
};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::common::heroes_info::HeroesInfo;
use crate::utils::ThatIsFine;
use alloc::ffi::NulError;
use alloc::format;
use alloc::rc::Rc;
use core::cell::{Ref, RefCell};
use pd::graphics::api::Cache;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::{
    bitmap, BitmapDrawMode, BitmapDrawModeExt, BitmapFlip, BitmapFlipExt, Graphics,
};

pub(super) struct Intro {
    campaign: Rc<Campaign>,
    tb_description: Rc<RefCell<TextBox>>,
    background: Rc<Bitmap<bitmap::api::Cache>>,
}

const MARGIN_X: i32 = UI_MARGIN_X + 40;

impl Intro {
    pub(super) fn new(campaign: Campaign) -> Self {
        let background = Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusScrollCrop")
            .expect("papyrusScrollCrop");

        Self {
            tb_description: Rc::new(RefCell::new(TextBox::new(
                SCREEN_WIDTH_I32 - MARGIN_X * 2,
                campaign.description,
            ))),
            campaign: Rc::new(campaign),
            background: Rc::new(background),
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) {
        let buttons_tracker = app_ctx.buttons_tracker();
        if buttons_tracker.a().pressed_this_frame() {
            let heroes = HeroesInfo::generate(app_ctx.random());
            app_ctx.open_scene(AppStateIntent::Game(
                Campaign::clone(&self.campaign),
                heroes,
            ));
        } else if buttons_tracker.b().pressed_this_frame() {
            app_ctx.open_scene(AppStateIntent::Home);
        }

        self.tb_description.borrow_mut().update(app_ctx);

        let campaign = Rc::clone(&self.campaign);
        let tb_description = Rc::clone(&self.tb_description);
        let background = Rc::clone(&self.background);
        app_ctx.gfx().defer(move |gfx| {
            Self::draw_ui(campaign, gfx, tb_description.borrow(), background).fine();
        });
    }

    fn draw_ui(
        campaign: Rc<Campaign>,
        gfx: &mut Graphics<Cache>,
        tb_description: Ref<TextBox>,
        background: Rc<Bitmap<bitmap::api::Cache>>,
    ) -> Result<(), NulError> {
        let mut line_gen = LineGen::new(39);
        let caption_y = line_gen.next();
        line_gen.next();
        line_gen.next();
        let description_y = line_gen.next();

        tb_description.draw_and_clean_topdown(
            MARGIN_X,
            description_y,
            SCREEN_HEIGHT_I32 - description_y,
            gfx,
        );


        let caption = format!("Campaign: {}", campaign.name);
        let caption_width = gfx.get_text_width(caption.clone(), None, 0)?;
        gfx.draw_text(caption, (SCREEN_WIDTH_I32 - caption_width) / 2, caption_y)?;

        draw_navigation_tips(gfx)?;

        // draw background
        let previous = gfx.set_draw_mode(BitmapDrawMode::WhiteTransparent);
        gfx.draw(background.as_ref(), 0, 0, BitmapFlip::Unflipped);
        let _ = gfx.set_draw_mode(previous);

        Ok(())
    }
}
