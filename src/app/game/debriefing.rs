use crate::app::app_context::AppContext;
use crate::app::game::game_context::GameContext;

pub struct Debriefing {}

impl Debriefing {
    pub(super) fn new(_app_ctx: &mut AppContext, _game_ctx: &mut GameContext) -> Self {
        Self {}
    }

    pub(crate) fn update(&self, _app_ctx: &mut AppContext, _game_ctx: &mut GameContext) {}
}
