use crate::app::app_context::AppContext;
use crate::app::game::game_context::GameContext;
use crate::app::game::game_state::GameStateIntent;
use crate::utils::ThatIsFine;

pub struct Briefing {}

impl Briefing {}

impl Briefing {
    pub(super) fn new(_app_ctx: &mut AppContext, _game_ctx: &mut GameContext) -> Self {
        Self {}
    }

    pub(crate) fn update(&self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        if app_ctx.buttons_tracker().a().pressed_this_frame() {
            if let Some(mission) = game_ctx.current_mission() {
                game_ctx.open_game_scene(GameStateIntent::Mission(mission))
            }
        }

        let campaign = game_ctx.campaign();

        app_ctx
            .gfx()
            .defer(move |gfx| gfx.draw_text(campaign.name, 40, 40).fine())
    }
}
