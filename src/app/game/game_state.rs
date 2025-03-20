use crate::app::app_context::AppContext;
use crate::app::campaign::{Campaign, CampaignMission};
use crate::app::game::briefing::Briefing;
use crate::app::game::common::heroes_info::HeroesInfo;
use crate::app::game::debriefing::Debriefing;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::Mission;
use alloc::boxed::Box;
use pd::graphics::color::Color;
use pd::graphics::Graphics;
use pd::system::prelude::SystemEvent;

pub enum GameState {
    // текст следующей миссии + можно посмотреть на своих героев
    Briefing(Box<Briefing>),
    // воюем
    Mission {
        campaign_mission: CampaignMission,
        heroes_info: HeroesInfo,
        object: Box<Option<Mission>>,
    },
    // Текст с результатами миссии, кнопка - следующая миссия
    Debriefing(Box<Option<Debriefing>>),
}

#[derive(Clone)]
pub enum GameStateIntent {
    Briefing(CampaignMission, HeroesInfo),
    Mission(CampaignMission, HeroesInfo),
    Debriefing,
}

impl GameState {
    pub(super) fn new(campaign: Campaign, heroes: HeroesInfo) -> Self {
        Self::briefing(campaign.missions[0].clone(), heroes)
    }

    pub(super) fn briefing(next_mission: CampaignMission, heroes: HeroesInfo) -> GameState {
        Self::Briefing(Box::new(Briefing::new(next_mission, heroes)))
    }
    pub(super) fn mission(campaign_mission: CampaignMission, heroes_info: HeroesInfo) -> GameState {
        Self::Mission {
            campaign_mission,
            heroes_info,
            object: Box::new(None),
        }
    }
    pub(super) fn debriefing() -> GameState {
        Self::Debriefing(Box::new(None))
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        match self {
            GameState::Briefing(briefing) => {
                briefing.update(app_ctx, game_ctx);
            }
            GameState::Mission {
                campaign_mission,
                heroes_info,
                object,
            } => {
                if object.is_none() {
                    *object = Box::new(Some(Mission::new(
                        campaign_mission.clone(),
                        heroes_info,
                        app_ctx,
                        game_ctx,
                    )));
                    // on start mission we need to cleanups the previous UI
                    Graphics::Cached().clear(Color::WHITE);
                }

                if let Some(object) = object.as_mut() {
                    object.update(app_ctx, game_ctx);
                }
            }
            GameState::Debriefing(debriefing) => {
                if debriefing.is_none() {
                    *debriefing = Box::new(Some(Debriefing::new(app_ctx, game_ctx)));
                }

                if let Some(debriefing) = debriefing.as_mut() {
                    debriefing.update(app_ctx, game_ctx);
                }
            }
        }
    }

    pub(super) fn on_event(
        &mut self,
        event: SystemEvent,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        match self {
            GameState::Mission { object, .. } => {
                if let Some(object) = object.as_mut() {
                    object.on_event(event, app_ctx, game_ctx);
                }
            }
            _ => {}
        }
    }
}
