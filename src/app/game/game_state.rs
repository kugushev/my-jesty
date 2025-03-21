use crate::app::app_context::AppContext;
use crate::app::campaign::{Campaign, CampaignMission};
use crate::app::game::briefing::Briefing;
use crate::app::game::common::heroes_info::HeroesInfo;
use crate::app::game::conclusion::Conclusion;
use crate::app::game::debriefing::Debriefing;
use crate::app::game::game_context::GameContext;
use crate::app::game::intro::Intro;
use crate::app::game::mission::Mission;
use alloc::boxed::Box;
use pd::system::prelude::SystemEvent;

pub enum GameState {
    Intro(Box<Intro>),
    Briefing(Box<Briefing>),
    Mission(Box<Mission>),
    Debriefing(Box<Debriefing>),
    Conclusion(Box<Conclusion>),
}

#[derive(Clone)]
pub enum GameStateIntent {
    Intro(Campaign, HeroesInfo),
    Briefing(CampaignMission, HeroesInfo),
    Mission(CampaignMission, HeroesInfo),
    Debriefing {
        heroes_info: HeroesInfo,
        mission: CampaignMission,
        success: bool,
    },
    Conclusion(Campaign, HeroesInfo),
}

impl GameState {
    pub(super) fn new(campaign: Campaign, heroes: HeroesInfo) -> Self {
        Self::intro(campaign, heroes)
    }

    pub(super) fn intro(campaign: Campaign, heroes: HeroesInfo) -> GameState {
        Self::Intro(Box::new(Intro::new(campaign, heroes)))
    }

    pub(super) fn briefing(next_mission: CampaignMission, heroes: HeroesInfo) -> GameState {
        Self::Briefing(Box::new(Briefing::new(next_mission, heroes)))
    }
    pub(super) fn mission(
        campaign_mission: CampaignMission,
        heroes_info: HeroesInfo,
        app_ctx: &mut AppContext,
    ) -> GameState {
        Self::Mission(Box::new(Mission::new(
            campaign_mission.clone(),
            &heroes_info,
            app_ctx,
        )))
    }
    pub(super) fn debriefing(
        mission: CampaignMission,
        heroes: HeroesInfo,
        success: bool,
    ) -> GameState {
        Self::Debriefing(Box::new(Debriefing::new(mission, heroes, success)))
    }

    pub(super) fn conclusion(campaign: Campaign, heroes: HeroesInfo) -> GameState {
        Self::Conclusion(Box::new(Conclusion::new(campaign, heroes)))
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        match self {
            GameState::Intro(intro) => intro.update(app_ctx, game_ctx),
            GameState::Briefing(briefing) => briefing.update(app_ctx, game_ctx),
            GameState::Mission(mission) => mission.update(app_ctx, game_ctx),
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
            GameState::Mission(mission) => {
                mission.on_event(event, app_ctx, game_ctx);
            }
            _ => {}
        }
    }
}
