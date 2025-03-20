use crate::app::app_context::AppContext;
use crate::app::campaign::Campaign;
use crate::app::game::common::heroes_info::HeroesInfo;
use crate::app::game::game_context::GameContext;
use crate::app::game::game_state::{GameState, GameStateIntent};
use pd::sys::ffi::PDSystemEvent;

mod attack;
mod briefing;
pub mod character;
pub mod common;
mod debriefing;
pub mod game_context;
pub mod game_state;
pub mod mission;

pub struct Game {
    context: GameContext,
    state: GameState,
}

impl Game {
    pub(super) fn new(campaign: Campaign, heroes: HeroesInfo) -> Self {
        Self {
            context: GameContext::new(campaign.clone()),
            state: GameState::new(campaign, heroes),
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) {
        self.state.update(app_ctx, &mut self.context);

        let intent = self.context.after_update();
        if let Some(intent) = intent {
            self.state = match intent {
                GameStateIntent::Briefing(mission, heroes) => GameState::briefing(mission, heroes),
                GameStateIntent::Mission(mission, heroes) => GameState::mission(mission, heroes),
                GameStateIntent::Debriefing => GameState::debriefing(),
            }
        }
    }

    pub(super) fn on_event(&mut self, event: PDSystemEvent, app_ctx: &mut AppContext) {
        self.state.on_event(event, app_ctx, &mut self.context);
    }
}
