use crate::app::app_context::AppContext;
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{draw_navigation_tips, LineGen, UI_MARGIN_X};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::core::heroes_info::HeroesInfo;
use crate::app::game::core::level::Level;
use crate::app::game::game_context::next_mission::NextMission;
use crate::app::game::game_context::GameContext;
use crate::app::game::game_state::GameStateIntent;
use crate::utils::ThatIsFine;
use alloc::ffi::NulError;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use core::cell::{Ref, RefCell};
use pd::graphics::api::Cache;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::{
    bitmap, BitmapDrawMode, BitmapDrawModeExt, BitmapFlip, BitmapFlipExt, Graphics,
};

pub struct Debriefing {
    success: bool,
    tb_description: Rc<RefCell<TextBox>>,
    name: Rc<String>,
    heroes: Rc<HeroesInfo>,
    background: Rc<Bitmap<bitmap::api::Cache>>,
}

const HEROES_TAB_WIDTH: i32 = 104;
const TAB_PADDING_X: i32 = 8;
const BRIEFING_TAB_WIDTH: i32 =
    SCREEN_WIDTH_I32 - UI_MARGIN_X * 2 - HEROES_TAB_WIDTH - TAB_PADDING_X;

impl Debriefing {
    pub(super) fn new(heroes: HeroesInfo, success: bool, game_ctx: &mut GameContext) -> Self {
        let background = Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaper")
            .expect("papyrusPaper");

        let finished_mission = game_ctx.missions_tracker().current();
        let description = if success {
            finished_mission.debriefing_success()
        } else {
            finished_mission.debriefing_failure()
        };

        Self {
            success,
            tb_description: Rc::new(RefCell::new(TextBox::new(BRIEFING_TAB_WIDTH, description))),
            name: Rc::new(finished_mission.name().to_string()),
            heroes: Rc::new(heroes),
            background: Rc::new(background),
        }
    }

    pub(super) fn update(&self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        self.handle_input(app_ctx, game_ctx);

        self.tb_description.borrow_mut().update(app_ctx);

        let success = self.success;
        let name = Rc::clone(&self.name);
        let td_description = Rc::clone(&self.tb_description);
        let heroes = Rc::clone(&self.heroes);
        let background = Rc::clone(&self.background);
        app_ctx.gfx().defer(move |gfx| {
            draw_ui(
                success,
                name,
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
            self.complete_mission(game_ctx);
        }
    }

    fn complete_mission(&self, game_ctx: &mut GameContext) {
        let mut tracker = game_ctx.missions_tracker();
        let next_mission = if self.success {
            tracker.complete_success()
        } else {
            tracker.complete_failure()
        };

        match next_mission {
            NextMission::Mission => {
                let level = if self.success {
                    Level::highest(self.heroes.as_ref())
                } else {
                    Level::lowest(self.heroes.as_ref())
                };

                game_ctx.open_game_scene(GameStateIntent::Briefing(
                    HeroesInfo::clone(&self.heroes),
                    level,
                ))
            }
            NextMission::Victory => game_ctx.open_game_scene(GameStateIntent::Conclusion {
                heroes_info: HeroesInfo::clone(&self.heroes),
                victory: true,
            }),
            NextMission::GameOver => game_ctx.open_game_scene(GameStateIntent::Conclusion {
                heroes_info: HeroesInfo::clone(&self.heroes),
                victory: false,
            }),
        }
    }
}

fn draw_ui(
    success: bool,
    name: Rc<String>,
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
    gfx.draw_text(name.as_ref(), UI_MARGIN_X, name_y)?;

    let heroes_x = UI_MARGIN_X + BRIEFING_TAB_WIDTH + TAB_PADDING_X;
    heroes.draw_ui(gfx, heroes_x, caption_y)?;

    draw_navigation_tips(gfx, false)?;

    // draw background
    let previous = gfx.set_draw_mode(BitmapDrawMode::WhiteTransparent);
    gfx.draw(background.as_ref(), 0, 0, BitmapFlip::Unflipped);
    let _ = gfx.set_draw_mode(previous);

    Ok(())
}
