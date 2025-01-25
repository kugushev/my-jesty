use crate::app::app_context::AppContext;
use crate::app::game::encounter::Encounter;
use crate::app::game::game_context::GameContext;
use alloc::boxed::Box;

pub enum GameState {
    Encounter(Box<Option<Encounter>>),
}

impl Default for GameState {
    fn default() -> Self {
        Self::Encounter(Box::new(None))
    }
}

impl GameState {
    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        match self {
            GameState::Encounter(encounter) => {
                if encounter.is_none() {
                    *encounter = Box::new(Some(Encounter::new(app_ctx, game_ctx)));
                }

                if let Some(encounter) = encounter.as_mut() {
                    encounter.update(app_ctx, game_ctx);
                }
            }
        }
    }
}
