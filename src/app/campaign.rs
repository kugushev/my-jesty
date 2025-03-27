pub mod green_invaders;

use crate::app::event::Event;
use crate::app::game::mission::map::zone::zone_level::ZoneLevel;
use alloc::vec::Vec;
use core::fmt::Debug;

pub struct Campaign {
    pub name: &'static str,
    pub description: &'static str,
    pub ending: &'static str,
    pub missions: Vec<CampaignMission>,
}

impl Debug for Campaign {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Campaign {{ name: {} }}", self.name)
    }
}

impl Clone for Campaign {
    fn clone(&self) -> Self {
        Self {
            name: self.name,
            description: self.description,
            ending: self.ending,
            missions: self.missions.iter().map(|m| m.clone()).collect(),
        }
    }
}

#[derive(Clone)]
pub struct CampaignMission {
    pub name: &'static str,
    pub briefing: &'static str,
    pub debriefing_success: &'static str,
    pub debriefing_failure: &'static str,
    pub spec: CampaignMissionSpec,
}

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

#[derive(Clone)]
pub struct CampaignMissionZone {
    pub level: ZoneLevel,
    pub units: i32,
    pub events: Vec<Event>,
}