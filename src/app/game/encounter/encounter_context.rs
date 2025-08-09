use crate::app::campaign::location::Location;
use crate::app::campaign::locations::Locations;
use crate::app::common::position::Position;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::encounter::map::zone::Zone;
use crate::app::game::encounter::popups::popup::Popup;
use crate::app::game::encounter::spells::spells_state::SpellsState;
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

pub struct EncounterContext {
    locations: Locations,
    spells: SpellsState,
    main_menu_intent: Option<MainMenuIntent>,
    log: VecDeque<String>,
    popups: Vec<Popup>,
}

impl EncounterContext {
    pub fn new(locations: Locations, spells: SpellsState) -> Self {
        Self {
            locations,
            spells,
            main_menu_intent: None,
            log: VecDeque::new(),
            popups: vec![],
        }
    }

    pub fn locations(&self) -> &Locations {
        &self.locations
    }

    pub fn spells(&self) -> &SpellsState {
        &self.spells
    }

    pub fn spells_mut(&mut self) -> &mut SpellsState {
        &mut self.spells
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

    pub fn log(&mut self, message: String) {
        self.log.push_back(message);
        const LOG_CAPACITY: usize = 256;
        if self.log.len() > LOG_CAPACITY {
            self.log.pop_front();
        }
    }

    pub fn request_popup(&mut self, message: String, position: Position) {
        self.popups.push(Popup::new(position, message));
    }

    pub fn take_popups(&mut self) -> Option<Vec<Popup>> {
        if self.popups.len() == 0 {
            return None;
        }
        Some(self.popups.drain(..).collect())
    }

    pub fn logs(&self) -> impl DoubleEndedIterator<Item = &String> {
        self.log.iter()
    }
}
