use crate::app::app_context::AppContext;
use crate::app::campaign::{Campaign, CampaignMission};
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{draw_navigation_tips, LineGen, UI_MARGIN_X};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::common::heroes_info::HeroesInfo;
use crate::app::game::game_context::GameContext;
use crate::app::game::game_state::GameStateIntent;
use crate::utils::ThatIsFine;
use alloc::ffi::NulError;
use alloc::rc::Rc;
use core::cell::{Ref, RefCell};
use pd::graphics::api::Cache;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::{
    bitmap, BitmapDrawMode, BitmapDrawModeExt, BitmapFlip, BitmapFlipExt, Graphics,
};

pub struct Debriefing {
    success: bool,
    tb_description: Rc<RefCell<TextBox>>,
    next_mission: Rc<CampaignMission>,
    heroes: Rc<HeroesInfo>,
    background: Rc<Bitmap<bitmap::api::Cache>>,
}

const HEROES_TAB_WIDTH: i32 = 104;
const TAB_PADDING_X: i32 = 8;
const BRIEFING_TAB_WIDTH: i32 =
    SCREEN_WIDTH_I32 - UI_MARGIN_X * 2 - HEROES_TAB_WIDTH - TAB_PADDING_X;

impl Debriefing {
    pub(super) fn new(mission: CampaignMission, heroes: HeroesInfo, success: bool) -> Self {
        let background = Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaper")
            .expect("papyrusPaper");

        let description = if success {
            mission.debriefing_success
        } else {
            mission.debriefing_failure
        };

        Self {
            success,
            tb_description: Rc::new(RefCell::new(TextBox::new(BRIEFING_TAB_WIDTH, description))),
            next_mission: Rc::new(mission),
            heroes: Rc::new(heroes),
            background: Rc::new(background),
        }
    }

    pub(super) fn update(&self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        self.handle_input(app_ctx, game_ctx);

        self.tb_description.borrow_mut().update(app_ctx);

        let success = self.success;
        let next_mission = Rc::clone(&self.next_mission);
        let td_description = Rc::clone(&self.tb_description);
        let heroes = Rc::clone(&self.heroes);
        let background = Rc::clone(&self.background);
        app_ctx.gfx().defer(move |gfx| {
            draw_ui(
                success,
                next_mission,
                heroes,
                td_description.borrow(),
                background,
                gfx,
            )
            .fine()
        })
    }

    fn handle_input(&self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        let buttons = app_ctx.buttons_tracker();
        if buttons.a().pressed_this_frame() {
            if game_ctx.incomplete_mission().is_some() {
                game_ctx.open_game_scene(GameStateIntent::Briefing(
                    CampaignMission::clone(&self.next_mission),
                    HeroesInfo::clone(&self.heroes),
                ))
            } else {
                game_ctx.open_game_scene(GameStateIntent::Conclusion(
                    Campaign::clone(&game_ctx.campaign()),
                    HeroesInfo::clone(&self.heroes),
                ))
            }
        }
    }
}

fn draw_ui(
    success: bool,
    next_mission: Rc<CampaignMission>,
    heroes: Rc<HeroesInfo>,
    tb_description: Ref<TextBox>,
    background: Rc<Bitmap<Cache>>,
    gfx: &mut Graphics<Cache>,
) -> Result<(), NulError> {
    let mut line_gen = LineGen::default();
    let caption_y = line_gen.next();
    line_gen.next();
    let name_y = line_gen.next();
    line_gen.next();
    let description_y = line_gen.next();

    tb_description.draw_and_clean_topdown(
        UI_MARGIN_X,
        description_y,
        SCREEN_HEIGHT_I32 - description_y,
        gfx,
    );

    let caption = if success {
        "MISSION SUCCESSFUL"
    } else {
        "MISSION FAILED"
    };
    gfx.draw_text(caption, UI_MARGIN_X, caption_y)?;
    gfx.draw_text(next_mission.name, UI_MARGIN_X, name_y)?;

    let heroes_x = UI_MARGIN_X + BRIEFING_TAB_WIDTH + TAB_PADDING_X;
    heroes.draw_ui(gfx, heroes_x, caption_y)?;

    draw_navigation_tips(gfx, false)?;

    // draw background
    let previous = gfx.set_draw_mode(BitmapDrawMode::WhiteTransparent);
    gfx.draw(background.as_ref(), 0, 0, BitmapFlip::Unflipped);
    let _ = gfx.set_draw_mode(previous);

    Ok(())
}
