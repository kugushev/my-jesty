use crate::app::campaign::locations::Locations;
use crate::app::campaign::mission_info::MissionInfo;
use crate::app::event::events::Events;
use crate::app::event::Event;
use crate::utils::SimpleRand;

pub struct Mission {
    info: MissionInfo,
    locations: Locations,
    events: Events,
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

pub struct MissionBuilder {
    pub info: MissionInfo,
    pub locations: Locations,
    pub events: Events,
}

impl MissionBuilder {
    pub fn build(self) -> Mission {
        Mission {
            info: self.info,
            locations: self.locations,
            events: self.events,
        }
    }
}

impl Mission {
    pub fn id(&self) -> MissionId {
        MissionId(self.info.id)
    }

    pub fn name(&self) -> &str {
        &self.info.name
    }

    pub fn next_mission_success(&self) -> MissionId {
        MissionId(self.info.next_mission_success)
    }
    pub fn next_mission_failure(&self) -> MissionId {
        MissionId(self.info.next_mission_failure)
    }

    pub fn briefing(&self) -> &'static str {
        self.info.briefing
    }

    pub fn debriefing_success(&self) -> &'static str {
        self.info.debriefing_success
    }

    pub fn debriefing_failure(&self) -> &'static str {
        self.info.debriefing_failure
    }

    pub fn locations(&self) -> &Locations {
        &self.locations
    }

    pub fn has_events(&self) -> bool {
        !self.events.events.is_empty()
    }

    pub fn get_random_event(&self, random: &mut SimpleRand) -> Option<&Event> {
        println!("Getting random event from {}", self.events.events.len());
        random.next_item(&self.events.events)
    }

    pub fn validate(&self) {
        let locations = self.locations();
        locations.validate();
    }
}
