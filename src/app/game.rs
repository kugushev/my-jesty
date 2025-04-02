use crate::app::app_context::AppContext;
use crate::app::campaign::Campaign;
use crate::app::common::ui::clear_screen;
use crate::app::game::common::heroes_info::HeroesInfo;
use crate::app::game::game_context::GameContext;
use crate::app::game::game_state::{GameState, GameStateIntent};
use pd::sys::ffi::PDSystemEvent;

mod briefing;
pub mod common;
mod conclusion;
mod debriefing;
pub mod game_context;
pub mod game_state;
mod intro;
pub mod mission;

pub struct Game {
    context: GameContext,
    state: GameState,
    scene_changed: bool,
    campaign: Campaign,
}

impl Game {
    pub(super) fn new(campaign: Campaign, heroes: HeroesInfo) -> Self {
        Self {
            context: GameContext::new(campaign.clone()),
            state: GameState::new(campaign.clone(), heroes),
            scene_changed: false,
            campaign,
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) {
        self.game_scene_switching_hack();

        self.state.update(app_ctx, &mut self.context);

        let intent = self.context.after_update();

        if let Some(intent) = intent {
            self.scene_changed = true;

            self.state = match intent {
                GameStateIntent::Intro(campaign, heroes) => GameState::intro(campaign, heroes),
                GameStateIntent::Briefing(mission, heroes) => GameState::briefing(mission, heroes),
                GameStateIntent::Mission(mission, heroes) => {
                    GameState::mission(mission, heroes, app_ctx)
                }
                GameStateIntent::Debriefing {
                    heroes_info,
                    mission,
                    success,
                } => GameState::debriefing(mission, heroes_info, success),
                GameStateIntent::Conclusion(campaign, heroes) => {
                    GameState::conclusion(campaign, heroes)
                }
            }
        }
    }

    pub(super) fn on_event(&mut self, event: PDSystemEvent, app_ctx: &mut AppContext) {
        self.state.on_event(event, app_ctx, &mut self.context);
    }

    fn game_scene_switching_hack(&mut self) {
        if self.scene_changed {
            clear_screen();
            self.scene_changed = false;
        }
    }
}
