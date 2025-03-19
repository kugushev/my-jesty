use crate::app::app_context::AppContext;
use crate::app::campaign::{Campaign, CampaignMission};
use crate::app::game::briefing::Briefing;
use crate::app::game::debriefing::Debriefing;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::Mission;
use alloc::boxed::Box;
use pd::system::prelude::SystemEvent;

pub enum GameState {
    // текст следующей миссии + можно посмотреть на своих героев
    Briefing(Box<Briefing>),
    // воюем
    Mission {
        campaign_mission: CampaignMission,
        object: Box<Option<Mission>>,
    },
    // Текст с результатами миссии, кнопка - следующая миссия
    Debriefing(Box<Option<Debriefing>>),
}

#[derive(Clone)]
pub enum GameStateIntent {
    Briefing(CampaignMission),
    Mission(CampaignMission),
    Debriefing,
}

impl GameState {
    pub(super) fn new(campaign: Campaign) -> Self {
        Self::briefing(campaign.missions[0].clone())
    }

    pub(super) fn briefing(next_mission: CampaignMission) -> GameState {
        Self::Briefing(Box::new(Briefing::new(next_mission)))
    }
    pub(super) fn mission(mission: CampaignMission) -> GameState {
        Self::Mission {
            campaign_mission: mission,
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
                object,
            } => {
                if object.is_none() {
                    *object = Box::new(Some(Mission::new(
                        campaign_mission.clone(),
                        app_ctx,
                        game_ctx,
                    )));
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
