use crate::app::campaign::adventure::Adventure;
use crate::app::campaign::locations::Locations;
use crate::app::common::io::open_text_file;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

pub struct Mission {
    root: String,
    model: Model,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct MissionId(i32);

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
    pub fn load(adventure: Adventure) -> Result<Vec<Mission>, String> {
        let path = format!("{}missions.json", adventure.root());
        let json = open_text_file(&path)?;
        let campaign = serde_json::from_str::<ModelRoot>(&json)
            .map_err(|e| format!("Failed to deserialize campaign: {}", e))?;
        Ok(campaign
            .missions
            .into_iter()
            .map(|model| Self {
                root: format!("{}m{}/", adventure.root(), model.id),
                model,
            })
            .collect())
    }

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

    pub fn load_briefing(&self) -> Result<String, String> {
        let path = format!("{}/briefing.txt", self.root);
        open_text_file(&path)
    }

    pub fn load_debriefing_success(&self) -> Result<String, String> {
        let path = format!("{}/debriefing_success.txt", self.root);
        open_text_file(&path)
    }

    pub fn load_debriefing_failure(&self) -> Result<String, String> {
        let path = format!("{}/debriefing_failure.txt", self.root);
        open_text_file(&path)
    }

    pub fn load_locations(&self) -> Result<Locations, String> {
        Locations::load(&self.root)
    }
}
