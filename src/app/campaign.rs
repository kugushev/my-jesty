pub mod campaign_info;
pub mod enemy_in_location;
pub mod enemy_kind;
pub mod location;
pub mod location_kind;
pub mod locations;
pub mod mission;
pub mod mission_info;

use crate::app::campaign::campaign_info::CampaignInfo;
use crate::app::campaign::mission::{Mission, MissionId};
use crate::app::hardcode::adventure::Adventure;
use alloc::collections::BTreeMap;
use alloc::string::ToString;
use alloc::vec::Vec;

pub struct Campaign {
    adventure: Adventure,
    info: CampaignInfo,
    first_mission_id: MissionId,
    missions: BTreeMap<MissionId, Mission>,
}

impl Campaign {
    pub fn new(adventure: Adventure, info: CampaignInfo, missions: Vec<Mission>) -> Campaign {
        let first_mission_id = missions.first().unwrap().id();

        let mut map = BTreeMap::new();
        for mission in missions.into_iter() {
            map.insert(mission.id(), mission);
        }

        Campaign {
            adventure,
            info,
            first_mission_id,
            missions: map,
        }
    }

    pub fn adventure(&self) -> Adventure {
        self.adventure
    }

    pub fn first_mission_id(&self) -> MissionId {
        self.first_mission_id
    }

    pub fn get_mission(&self, id: MissionId) -> Option<&Mission> {
        self.missions.get(&id)
    }

    pub fn intro(&self) -> &'static str {
        self.info.intro
    }

    pub fn outro_victory(&self) -> &'static str {
        self.info.outro_victory
    }

    pub fn outro_fail(&self) -> &'static str {
        self.info.outro_failure
    }

    pub fn validate(&self) {
        println!("Validating campaign");
        self.validate_missions_ordering();
        self.validate_missions();
    }

    fn validate_missions_ordering(&self) {
        match self.missions.get(&self.first_mission_id) {
            None => println!("VERR: First mission not found"),
            Some(_) => println!("First mission is OK"),
        }

        for mission in self.missions.values() {
            {
                let success = mission.next_mission_success();
                if !success.is_game_over() && !success.is_victory() {
                    if !self.missions.contains_key(&success) {
                        println!(
                            "VERR: No mission found for success from {:?}. Id that not found {:?}",
                            mission.id(),
                            success
                        );
                    }
                }
            }
            {
                let failure = mission.next_mission_failure();
                if !failure.is_game_over() && !failure.is_victory() {
                    if !self.missions.contains_key(&failure) {
                        println!(
                            "VERR: No mission found for failure from {:?}. Id that not found {:?}",
                            mission.id(),
                            failure
                        );
                    }
                }
            }
        }

        println!("All missions are valid")
    }

    fn validate_missions(&self) {
        for mission in self.missions.values() {
            println!("Validate mission {:?}", mission.id());
            mission.validate();
        }
    }
}
