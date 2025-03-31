mod darkest_age;
mod green_invaders;
pub mod green_invaders_old;
mod homecoming;
mod mercenaries;

use alloc::boxed::Box;
use crate::app::campaign::darkest_age::DARKEST_AGE;
use crate::app::campaign::green_invaders::GREEN_INVADERS;
use crate::app::campaign::homecoming::HOMECOMING;
use crate::app::campaign::mercenaries::MERCENARIES;
use crate::app::event::Event;
use crate::app::game::mission::map::zone::zone_level::ZoneLevel;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Debug;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Campaign {
    pub name: String,
    pub description: String,
    pub ending: String,
    pub missions: Vec<CampaignMission>,
}

impl Debug for Campaign {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Campaign {{ name: {} }}", self.name)
    }
}

impl Campaign {
    pub fn deserialize(json: &'static str) -> Option<Box<Campaign>> {
        match serde_json::from_str(json) {
            Ok(campaign) => Some(campaign),
            Err(err) => {
                println!("Failed to deserialize campaign {err}. Text: {json}");
                None
            }
        }
    }

    pub fn all_campaigns() -> Vec<&'static str> {
        vec![GREEN_INVADERS, DARKEST_AGE, MERCENARIES, HOMECOMING]
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct CampaignMission {
    pub name: String,
    pub briefing: String,
    pub debriefing_success: String,
    pub debriefing_failure: String,
    pub spec: CampaignMissionSpec,
}

#[derive(Serialize, Deserialize)]
pub struct CampaignMissionSpec {
    pub zones: Vec<CampaignMissionZone>,
}

impl Clone for CampaignMissionSpec {
    fn clone(&self) -> Self {
        Self {
            zones: self.zones.iter().map(|z| z.clone()).collect(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct CampaignMissionZone {
    pub level: ZoneLevel,
    pub units: i32,
    pub events: Vec<Event>,
}
