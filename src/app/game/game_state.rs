use crate::app::app_context::AppContext;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::Mission;
use alloc::boxed::Box;
use pd::system::prelude::SystemEvent;

pub enum GameState {
    // текст следующей миссии + можно посмотреть на своих героев
    // Briefing(),
    // воюем
    Mission(Box<Option<Mission>>),
    // Текст с результатами миссии, кнопка - следующая миссия
    // Debriefing()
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

    pub(super) fn on_event(&mut self, event: SystemEvent, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        match self {
            GameState::Mission(mission) => {
                if let Some(mission) = mission.as_mut() {
                    mission.on_event(event, app_ctx, game_ctx);
                }
            }
        }
    }
}
