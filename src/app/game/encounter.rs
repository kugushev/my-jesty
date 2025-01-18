use crate::app::app_context::AppContext;
use crate::app::game::game_context::GameContext;

pub struct Encounter {}

impl Encounter {
    pub(super) fn new() -> Self {
        Self {}
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {}
}
