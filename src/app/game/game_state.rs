use crate::app::app_context::AppContext;
use crate::app::campaign::mission::Mission;
use crate::app::campaign::Campaign;
use crate::app::game::briefing::Briefing;
use crate::app::game::conclusion::Conclusion;
use crate::app::game::core::heroes_info::HeroesInfo;
use crate::app::game::debriefing::Debriefing;
use crate::app::game::game_context::GameContext;
use crate::app::game::intro::Intro;
use crate::app::game::encounter::Encounter;
use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use pd::system::prelude::SystemEvent;

pub enum GameState {
    Intro(Box<Intro>),
    Briefing(Box<Briefing>),
    Encounter(Box<Encounter>),
    Debriefing(Box<Debriefing>),
    Conclusion(Box<Conclusion>),
}

pub enum GameStateIntent {
    Intro(HeroesInfo),
    Briefing(HeroesInfo),
    Encounter(HeroesInfo),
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
    pub(super) fn intro(
        heroes: HeroesInfo,
        game_ctx: &mut GameContext,
    ) -> Result<GameState, String> {
        Ok(Self::Intro(Box::new(Intro::new(heroes, game_ctx)?)))
    }

    pub(super) fn briefing(heroes: HeroesInfo, game_ctx: &mut GameContext) -> Result<GameState, String> {
        let briefing = Briefing::new(heroes, game_ctx)?;
        Ok(Self::Briefing(Box::new(briefing)))
    }
    pub(super) fn encounter(
        heroes_info: HeroesInfo,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) -> Result<GameState, String> {
        Ok(Self::Encounter(Box::new(Encounter::new(
            &heroes_info,
            app_ctx,
            game_ctx,
        )?)))
    }
    pub(super) fn debriefing(
        heroes: HeroesInfo,
        success: bool,
        game_ctx: &mut GameContext,
    ) -> Result<GameState, String> {
        let debriefing = Debriefing::new(heroes, success, game_ctx)?;
        Ok(Self::Debriefing(Box::new(debriefing)))
    }

    pub(super) fn conclusion(
        heroes: HeroesInfo,
        victory: bool,
        game_ctx: &mut GameContext,
    ) -> Result<GameState, String> {
        Ok(Self::Conclusion(Box::new(Conclusion::new(
            heroes, victory, game_ctx,
        )?)))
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
            GameState::Encounter(mission) => {
                mission.on_event(event, app_ctx, game_ctx);
            }
            _ => {}
        }
    }
}
