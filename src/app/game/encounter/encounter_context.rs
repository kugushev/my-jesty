use crate::app::campaign::location::Location;
use crate::app::campaign::locations::Locations;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::encounter::map::zone::Zone;

pub struct EncounterContext {
    locations: Locations,
    main_menu_intent: Option<MainMenuIntent>,
}

impl EncounterContext {
    pub fn new(locations: Locations) -> Self {
        Self {
            locations,
            main_menu_intent: None,
        }
    }

    pub fn locations(&self) -> &Locations {
        &self.locations
    }

    pub fn get_location(&self, zone: Zone) -> Option<&Location> {
        self.locations
            .items()
            .get(zone.id().location_idx() as usize)
    }

    pub fn open_menu(&mut self, intent: MainMenuIntent) {
        self.main_menu_intent = Some(intent);
    }

    pub(super) fn take_main_menu_intent(&mut self) -> Option<MainMenuIntent> {
        self.main_menu_intent.take()
    }
}
