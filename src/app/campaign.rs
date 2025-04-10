pub mod enemy_in_location;
pub mod enemy_kind;
pub mod location;
pub mod location_kind;
pub mod locations;
pub mod mission;
pub mod campaign_info;
pub mod mission_info;

use crate::app::campaign::mission::{Mission, MissionId};
use crate::app::common::io::open_text_file;
use crate::app::event::events::all_events;
use crate::app::event::Event;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};
use pd::fs::Fs;
use crate::app::campaign::campaign_info::CampaignInfo;
use crate::app::campaign::mission_info::MissionsInfo;
use crate::app::hardcode::adventure::Adventure;

pub struct Campaign {
    adventure: Adventure,
    first_mission_id: MissionId,
    missions: BTreeMap<MissionId, Mission>,
    events: Vec<Event>,
}

impl Campaign {

    pub fn new(info: CampaignInfo, missions: Vec<Mission>) -> Campaign {
        Campaign {
            adventure: Adventure::GreenInvaders,
            first_mission_id: MissionId(1),
            missions: BTreeMap::new(),
            events: Vec::new(),
        }
    }
    pub fn load(adventure: Adventure) -> Option<Self> {
        println!("Loading Campaign",);
        let campaign = adventure.load();
        println!("Loaded Campaign",);
        return None;

        // let missions = Mission::load(adventure.clone())?;
        //
        // let first_mission_id = match missions.first() {
        //     Some(mission) => mission.id(),
        //     None => {
        //         println!("Campaign loaded with empty missions");
        //         return None;
        //     }
        // };
        //
        // let mut map = BTreeMap::new();
        // for mission in missions.into_iter() {
        //     map.insert(mission.id(), mission);
        // }
        //
        // Some(Self {
        //     adventure,
        //     first_mission_id,
        //     missions: map,
        //     events: all_events(),
        // })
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

    pub fn load_intro(&self) -> Option<String> {
        // let path = format!("{}/intro.txt", self.adventure.root());
        // open_text_file(&path)
        None
    }

    pub fn load_outro_victory(&self) -> Option<String> {
        // let path = format!("{}/outro_victory.txt", self.adventure.root());
        // open_text_file(&path)
        None
    }

    pub fn load_outro_fail(&self) -> Option<String> {
        // let path = format!("{}/outro_fail.txt", self.adventure.root());
        // open_text_file(&path)
        None
    }

    pub fn validate(&self) {
        println!("Validating campaign");
        match self.load_intro() {
            None => println!("VERR: No Intro"),
            Some(_) => println!("Intro loaded successfully"),
        }
        match self.load_outro_victory() {
            None => println!("VERR: No Intro"),
            Some(_) => println!("Intro loaded successfully"),
        }
        match self.load_outro_fail() {
            None => println!("VERR: No Intro"),
            Some(_) => println!("Intro loaded successfully"),
        }

        self.validate_missions_ordering();
        self.validate_missions();
        self.validate_events();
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

    fn validate_events(&self) {
        println!("Validating events");
        for event in self.events.iter() {
            event.validate();
        }
    }
}
