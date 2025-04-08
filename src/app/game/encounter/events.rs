mod events_icon;
pub mod events_menu;
mod events_per_zone;
mod events_zone_status;

use alloc::vec;
use crate::app::app_context::AppContext;
use crate::app::campaign::locations::Locations;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::event::Event;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::events::events_per_zone::EventsPerZone;
use crate::app::game::encounter::events::events_zone_status::EventsZoneStatus;
use crate::app::game::encounter::map::zone::Zone;
use crate::app::game::encounter::map::Map;
use crate::utils::SimpleRand;
use alloc::vec::Vec;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::{bitmap, BitmapFlipExt};
use crate::app::campaign::mission::Mission;

pub struct MissionEvents {
    question: Bitmap<bitmap::api::Cache>,
    dot: Bitmap<bitmap::api::Cache>,
    zones: Vec<EventsPerZone>,
}

impl MissionEvents {
    pub(super) fn new(map: &Map, random: &mut SimpleRand) -> Self {
        let question =
            Bitmap::<bitmap::api::Cache>::load("assets/img/icons/events/question_dotles")
                .expect("question_dotles");
        let dot = Bitmap::<bitmap::api::Cache>::load("assets/img/icons/events/dot").expect("dot");

        // todo: add events
        // let zones = map
        //     .enemies_zones()
        //     .filter_map(|z| {
        //         get_random_event(z.data(), random).map(|e| EventsPerZone::new(z.zone(), e))
        //     })
        //     .collect();

        Self {
            question,
            dot,
            zones: vec![],
        }
    }

    pub(super) fn update(
        &mut self,
        enemies: &Enemies,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
    ) {
        for events_per_zone in self.zones.iter_mut() {
            events_per_zone.update(enemies, &self.question, &self.dot, v_screen, app_ctx);
        }
    }

    pub fn visible_events(&self) -> impl Iterator<Item = (Position, Zone, &Event)> {
        self.zones.iter().filter_map(|epz| {
            if let Some(icon) = epz.status().as_shown() {
                Some((icon.position(), *epz.zone(), epz.event()))
            } else {
                None
            }
        })
    }

    pub(crate) fn complete_event(&mut self, zone: Zone) {
        let found = self.zones.iter_mut().find(|z| z.zone().id() == zone.id());
        if let Some(epz) = found {
            let status = epz.status_mut();
            *status = EventsZoneStatus::Completed
        } else {
            println!("Zone not found {:?}", zone.id());
        }
    }
}

fn get_random_event(mission_zone: &Locations, random: &mut SimpleRand) -> Option<Event> {
    // if mission_zone.events.is_empty() {
    //     return None;
    // }
    // 
    // random.next_item(&mission_zone.events).map(|e| e.clone())
    None
}
