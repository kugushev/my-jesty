use crate::app::app_context::AppContext;
use crate::app::app_state::AppStateIntent;
use crate::app::campaign::{Campaign, CampaignMission};
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{draw_navigation_tips, LineGen, UI_FOOTER_Y, UI_MARGIN_X};
use crate::app::common::v_screen::SCREEN_WIDTH_I32;
use crate::app::game::game_context::GameContext;
use crate::app::game::game_state::GameStateIntent;
use crate::app::game::mission::Mission;
use crate::utils::ThatIsFine;
use alloc::ffi::NulError;
use alloc::rc::Rc;
use core::cell::{Ref, RefCell};
use pd::graphics::api::Cache;
use pd::graphics::Graphics;

pub struct Briefing {
    tb_description: Rc<RefCell<TextBox>>,
    next_mission: Rc<CampaignMission>,
}

impl Briefing {
    pub(super) fn new(next_mission: CampaignMission) -> Self {
        Self {
            tb_description: Rc::new(RefCell::new(TextBox::new(
                SCREEN_WIDTH_I32 - UI_MARGIN_X * 2,
                next_mission.briefing,
            ))),
            next_mission: Rc::new(next_mission),
        }
    }

    pub(crate) fn update(&self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        Self::handle_input(app_ctx, game_ctx);

        self.tb_description.borrow_mut().update(app_ctx);

        let next_mission = Rc::clone(&self.next_mission);
        let td_description = Rc::clone(&self.tb_description);
        app_ctx
            .gfx()
            .defer(move |gfx| draw_ui(next_mission, td_description.borrow(), gfx).fine())
    }

    fn handle_input(app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        let buttons = app_ctx.buttons_tracker();
        if buttons.a().pressed_this_frame() {
            if let Some(mission) = game_ctx.current_mission() {
                game_ctx.open_game_scene(GameStateIntent::Mission(mission))
            }
        } else if buttons.b().pressed_this_frame() {
            app_ctx.open_scene(AppStateIntent::Intro(Campaign::clone(&game_ctx.campaign())))
        }
    }
}

fn draw_ui(
    next_mission: Rc<CampaignMission>,
    tb_description: Ref<TextBox>,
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
        UI_FOOTER_Y - description_y,
        gfx,
    );

    gfx.draw_text("BRIEFING", UI_MARGIN_X, caption_y)?;
    gfx.draw_text(next_mission.name, UI_MARGIN_X, name_y)?;

    draw_navigation_tips(gfx)?;

    Ok(())
}
