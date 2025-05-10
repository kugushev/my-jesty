use crate::app::app_context::AppContext;
use crate::app::game::briefing::Briefing;
use crate::app::game::conclusion::Conclusion;
use crate::app::game::core::heroes_info::HeroesInfo;
use crate::app::game::debriefing::Debriefing;
use crate::app::game::encounter::Encounter;
use crate::app::game::game_context::GameContext;
use crate::app::game::intro::Intro;
use alloc::boxed::Box;
use pd::system::prelude::SystemEvent;
use crate::app::game::core::level::Level;

pub enum GameState {
    Intro(Box<Intro>),
    Briefing(Box<Briefing>),
    Encounter(Box<Encounter>),
    Debriefing(Box<Debriefing>),
    Conclusion(Box<Conclusion>),
}

pub enum GameStateIntent {
    Intro(HeroesInfo),
    Briefing(HeroesInfo, Level),
    Encounter(HeroesInfo, Level),
    Debriefing {
        heroes_info: HeroesInfo,
        success: bool,
    },
    Conclusion {
        heroes_info: HeroesInfo,
        victory: bool,
    },
}

impl GameState {
    pub(super) fn intro(heroes: HeroesInfo, game_ctx: &mut GameContext) -> Self {
        Self::Intro(Box::new(Intro::new(heroes, game_ctx)))
    }

    pub(super) fn briefing(heroes: HeroesInfo, level: Level, game_ctx: &mut GameContext) -> GameState {
        let briefing = Briefing::new(heroes, level, game_ctx);
        Self::Briefing(Box::new(briefing))
    }
    pub(super) fn encounter(
        heroes_info: HeroesInfo,
        level: Level,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) -> GameState {
        Self::Encounter(Box::new(Encounter::new(&heroes_info, level, app_ctx, game_ctx)))
    }
    pub(super) fn debriefing(
        heroes: HeroesInfo,
        success: bool,
        game_ctx: &mut GameContext,
    ) -> GameState {
        let debriefing = Debriefing::new(heroes, success, game_ctx);
        Self::Debriefing(Box::new(debriefing))
    }

    pub(super) fn conclusion(
        heroes: HeroesInfo,
        victory: bool,
        game_ctx: &mut GameContext,
    ) -> GameState {
        Self::Conclusion(Box::new(Conclusion::new(heroes, victory, game_ctx)))
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        match self {
            GameState::Intro(intro) => intro.update(app_ctx, game_ctx),
            GameState::Briefing(briefing) => briefing.update(app_ctx, game_ctx),
            GameState::Encounter(mission) => mission.update(app_ctx, game_ctx),
            GameState::Debriefing(debriefing) => debriefing.update(app_ctx, game_ctx),
            GameState::Conclusion(conclusion) => conclusion.update(app_ctx, game_ctx),
        }
    }

    pub(super) fn on_event(
        &mut self,
        event: SystemEvent,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        match self {
            GameState::Encounter(encounter) => {
                encounter.on_event(event, app_ctx, game_ctx);
            }
            _ => {}
        }
    }
}
