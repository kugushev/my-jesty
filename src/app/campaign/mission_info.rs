use crate::app::campaign::enemy_in_location::EnemyInLocation;
use alloc::vec::Vec;

#[derive(Clone)]
pub struct MissionInfo {
    pub id: i32,
    pub name: &'static str,
    pub briefing: &'static str,
    pub debriefing_success: &'static str,
    pub debriefing_failure: &'static str,
    pub next_mission_success: i32,
    pub next_mission_failure: i32
}

pub struct MissionsInfo {
    pub missions: Vec<MissionInfo>,
}