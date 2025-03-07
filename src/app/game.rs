use pd::sys::ffi::PDSystemEvent;
use crate::app::app_context::AppContext;
use crate::app::game::game_context::GameContext;
use crate::app::game::game_state::GameState;

mod attack;
pub mod character;
pub mod game_context;
pub mod game_state;
pub mod mission;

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

    pub(super) fn on_event(&mut self, event: PDSystemEvent, app_ctx: &mut AppContext) {
        self.game_state.on_event(event, app_ctx, &mut self.context);
    }
}
