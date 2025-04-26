use crate::app::app_context::AppContext;
use crate::app::campaign::location::Location;
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{LineGen, UI_MARGIN_X};
use crate::app::common::v_screen::{VScreen, SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::map::zone::zone_id::ZoneId;
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::format;
use alloc::rc::Rc;
use core::cell::RefCell;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapDrawMode, BitmapDrawModeExt, BitmapFlip, BitmapFlipExt};

pub(super) struct ZoneInfoMenu {
    zone_id: ZoneId,
    location: Location,
    background: Rc<Bitmap<bitmap::api::Cache>>,
    tb_description: Rc<RefCell<TextBox>>,
}

impl ZoneInfoMenu {
    pub(super) fn new(zone_id: ZoneId, location: Location) -> ZoneInfoMenu {
        let background =
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperHorizontal0")
                .expect("papyrusPaper");
        const DESCRIPTION_WIDTH: i32 = SCREEN_WIDTH_I32 - UI_MARGIN_X * 2;

        let tb_description = Rc::new(RefCell::new(TextBox::new(
            DESCRIPTION_WIDTH,
            location.description,
        )));
        Self {
            zone_id,
            location,
            background: Rc::new(background),
            tb_description,
        }
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
        _enc_ctx: &mut EncounterContext,
    ) {
        self.tb_description.borrow_mut().update(app_ctx);

        let zone_level = v_screen.map_spec().get_zone_level(self.zone_id);
        let name = self.location.name;
        let background = self.background.clone();
        let td_description = Rc::clone(&self.tb_description);
        app_ctx.gfx().defer(move |gfx| {
            gfx.clear(Color::WHITE.into());

            let mut line_gen = LineGen::default();
            let name_y = line_gen.next();
            line_gen.next();
            let level_y = line_gen.next();
            line_gen.next();
            let description_y = line_gen.next();

            td_description.borrow_mut().draw_and_clean_topdown(
                UI_MARGIN_X,
                description_y,
                SCREEN_HEIGHT_I32 - description_y,
                gfx,
            );

            gfx.draw_text(name, UI_MARGIN_X, name_y).fine();
            gfx.draw_text(
                format!("Enemies Level: {}", zone_level.value()),
                UI_MARGIN_X,
                level_y,
            )
            .fine();

            // draw background
            let previous = gfx.set_draw_mode(BitmapDrawMode::WhiteTransparent);
            gfx.draw(background.as_ref(), 0, 0, BitmapFlip::Unflipped);
            let _ = gfx.set_draw_mode(previous);
        });
    }
}
