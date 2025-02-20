use crate::app::app_context::AppContext;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::Mission;
use alloc::boxed::Box;

pub enum GameState {
    Mission(Box<Option<Mission>>),
}

impl Default for GameState {
    fn default() -> Self {
        Self::Mission(Box::new(None))
    }
}

impl GameState {
    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        match self {
            GameState::Mission(mission) => {
                if mission.is_none() {
                    *mission = Box::new(Some(Mission::new(app_ctx, game_ctx)));
                }

                if let Some(mission) = mission.as_mut() {
                    mission.update(app_ctx, game_ctx);
                }
            }
        }
    }
}
