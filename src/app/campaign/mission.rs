use crate::app::campaign::locations::Locations;
use crate::app::campaign::mission_info::MissionInfo;
use crate::app::common::io::open_text_file;
use crate::app::event::events::Events;
use crate::app::event::Event;
use crate::app::game::encounter::map::zone::zone_id::ZoneId;
use crate::utils::SimpleRand;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use pd::fs::Fs;
use serde::Deserialize;
use crate::app::hardcode::adventure::Adventure;

pub struct MissionBuilder {
    pub info: MissionInfo,
    pub locations: Locations,
    pub events: Events,
}

impl MissionBuilder {
    pub(crate) fn build(self) -> Mission {
        Mission {
            model: self.info,
            root: String::new()
        }
    }
}

pub struct Mission {
    root: String,
    model: MissionInfo,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct MissionId(pub i32);

impl MissionId {
    pub fn is_victory(&self) -> bool {
        self.0 == 0
    }
    pub fn is_game_over(&self) -> bool {
        self.0 == -1
    }
}

#[derive(Deserialize)]
struct ModelRoot {
    missions: Vec<Model>,
}

#[derive(Deserialize)]
pub struct Model {
    id: i32,
    name: String,
    next_mission_success: i32,
    next_mission_failure: i32,
}

impl Mission {
    pub fn load(adventure: Adventure) -> Option<Vec<Mission>> {
        // let path = format!("{}missions.json", adventure.root());
        // if let Some(json) = open_text_file(&path) {
        //     match serde_json::from_str::<ModelRoot>(&json) {
        //         Ok(model) => Some(
        //             model
        //                 .missions
        //                 .into_iter()
        //                 .map(|model| Self::new(adventure, model))
        //                 .collect(),
        //         ),
        //         Err(err) => {
        //             println!("Error on deserializing model: {}", err);
        //             None
        //         }
        //     }
        // } else {
            None
        // }
    }

    // fn new(adventure: Adventure, model: Model) -> Self {
    //     let root = format!("{}m{}/", adventure.root(), model.id);
    //     Self { root, model }
    // }

    // todo: validate numbers

    pub fn id(&self) -> MissionId {
        MissionId(self.model.id)
    }

    pub fn name(&self) -> &str {
        &self.model.name
    }

    pub fn next_mission_success(&self) -> MissionId {
        MissionId(self.model.next_mission_success)
    }
    pub fn next_mission_failure(&self) -> MissionId {
        MissionId(self.model.next_mission_failure)
    }

    pub fn load_briefing(&self) -> Option<String> {
        let path = format!("{}briefing.txt", self.root);
        open_text_file(&path)
    }

    pub fn load_debriefing_success(&self) -> Option<String> {
        let path = format!("{}debriefing_success.txt", self.root);
        open_text_file(&path)
    }

    pub fn load_debriefing_failure(&self) -> Option<String> {
        let path = format!("{}debriefing_failure.txt", self.root);
        open_text_file(&path)
    }

    pub fn load_locations(&self) -> Option<Locations> {
        Locations::load(&self.root)
    }

    pub fn has_events(&self, zone_id: ZoneId) -> bool {
        let folder_path = self.get_events_folder(zone_id);
        let fs = Fs::Cached();
        let mut events_count = 0;
        let read_dir_result = fs.read_dir(folder_path, |_| events_count += 1, true);
        if read_dir_result.is_err() {
            println!("Folder events not found for zone {:?}", zone_id);
        }
        events_count > 0
    }

    pub fn get_random_event(&self, zone_id: ZoneId, random: &mut SimpleRand) -> Option<Event> {
        let folder_path = self.get_events_folder(zone_id);
        let fs = Fs::Cached();
        let mut events_paths = vec![];
        let read_dir_result = fs.read_dir(&folder_path, |path| events_paths.push(path), true);
        if read_dir_result.is_err() {
            println!("Folder events not found for zone {:?}", zone_id);
            return None;
        }

        let event_path = random.next_item(&events_paths);
        match event_path {
            None => {
                println!("No events found for zone {:?}", zone_id);
                None
            }
            Some(path) => {
                // todo: use real event
                // let full_path = format!("{}/{}", folder_path, path);
                // Event::load(&full_path)
                None
            }
        }
    }

    fn get_events_folder(&self, zone_id: ZoneId) -> String {
        format!("{}events{}", self.root, zone_id.location_idx())
    }

    pub fn validate(&self) {
        if self.load_briefing().is_none() {
            println!("VERR: Missing briefing in {}", self.model.id);
        }
        if self.load_debriefing_success().is_none() {
            println!("VERR: Missing debriefing success in {}", self.model.id);
        }
        if self.load_debriefing_failure().is_none() {
            println!("VERR: Missing debriefing failure in {}", self.model.id);
        }
        let locations = match self.load_locations() {
            None => {
                println!("VERR: Missing locations in {}", self.model.id);
                return;
            }
            Some(locations) => locations,
        };

        locations.validate();
    }
}
