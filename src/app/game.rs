use crate::app::app_context::AppContext;
use crate::app::campaign::Campaign;
use crate::app::common::ui::clear_screen;
use crate::app::game::core::heroes_info::HeroesInfo;
use crate::app::game::game_context::GameContext;
use crate::app::game::game_state::{GameState, GameStateIntent};
use alloc::rc::Rc;
use alloc::string::String;
use pd::sys::ffi::PDSystemEvent;

mod briefing;
mod conclusion;
pub mod core;
mod debriefing;
pub mod game_context;
pub mod game_state;
mod intro;
pub mod encounter;

pub struct Game {
    context: GameContext,
    state: GameState,
    scene_changed: bool,
}

impl Game {
    pub(super) fn new(campaign: Campaign, heroes: HeroesInfo) -> Result<Self, String> {
        let mut context = GameContext::new(campaign)?;
        let state = GameState::intro(heroes, &mut context)?;
        Ok(Self {
            context,
            state,
            scene_changed: false,
        })
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) {
        self.game_scene_switching_hack();

        self.state.update(app_ctx, &mut self.context);

        let intent = self.context.after_update();

        if let Some(intent) = intent {
            self.scene_changed = true;

            let new_state = match intent {
                GameStateIntent::Intro(heroes) => GameState::intro(heroes, &mut self.context),
                GameStateIntent::Briefing(heroes) => GameState::briefing(heroes, &mut self.context),
                GameStateIntent::Encounter(heroes) => {
                    GameState::encounter(heroes, app_ctx, &mut self.context)
                }
                GameStateIntent::Debriefing {
                    heroes_info,
                    success,
                } => GameState::debriefing(heroes_info, success, &mut self.context),
                GameStateIntent::Conclusion {
                    heroes_info,
                    victory,
                } => GameState::conclusion(heroes_info, victory, &mut self.context),
            };

            match new_state {
                Ok(new_state) => self.state = new_state,
                Err(error) => {
                    // todo: how to show these logs to user?
                    println!("Error while opening game scene {}", error);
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
