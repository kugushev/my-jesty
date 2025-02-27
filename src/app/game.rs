use crate::app::app_context::AppContext;
use crate::app::game::game_context::GameContext;
use crate::app::game::game_state::GameState;

pub mod character;
pub mod mission;
pub mod game_context;
pub mod game_state;
mod attack;

pub struct Game {
    context: GameContext,
    game_state: GameState,
}

impl Game {
    pub(super) fn new() -> Self {
        Self {
            context: GameContext::default(),
            game_state: Default::default(),
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) {
        self.game_state.update(app_ctx, &mut self.context);
    }
}
