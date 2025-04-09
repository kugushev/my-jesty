pub mod events_icon;
mod events_per_zone;
mod events_zone_status;

use crate::app::app_context::AppContext;
use crate::app::campaign::mission::Mission;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::event::Event;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::events_view::events_per_zone::EventsPerZone;
use crate::app::game::encounter::events_view::events_zone_status::EventsZoneStatus;
use crate::app::game::encounter::map::zone::Zone;
use crate::app::game::encounter::map::Map;
use alloc::vec;
use alloc::vec::Vec;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::{bitmap, BitmapFlipExt};

pub struct EventsView {
    question: Bitmap<bitmap::api::Cache>,
    dot: Bitmap<bitmap::api::Cache>,
    events: Vec<EventsPerZone>,
}

impl EventsView {
    pub(super) fn new(map: &Map, current_mission: &Mission) -> Self {
        let question =
            Bitmap::<bitmap::api::Cache>::load("assets/img/icons/events/question_dotles")
                .expect("question_dotles");
        let dot = Bitmap::<bitmap::api::Cache>::load("assets/img/icons/events/dot").expect("dot");

        let mut zones = vec![];
        for zone in map.enemies_zones() {
            if current_mission.has_events(zone.id()) {
                zones.push(EventsPerZone::new(*zone))
            }
        }

        Self {
            question,
            dot,
            events: zones,
        }
    }

    pub(super) fn update(
        &mut self,
        enemies: &Enemies,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
    ) {
        for events_per_zone in self.events.iter_mut() {
            events_per_zone.update(enemies, &self.question, &self.dot, v_screen, app_ctx);
        }
    }

    pub fn visible_events(&self) -> impl Iterator<Item = (Position, Zone)> + use<'_> {
        self.events.iter().filter_map(|epz| {
            if let Some(icon) = epz.status().as_shown() {
                Some((icon.position(), *epz.zone()))
            } else {
                None
            }
        })
    }

    pub(crate) fn complete_event(&mut self, zone: Zone) {
        let found = self.events.iter_mut().find(|z| z.zone().id() == zone.id());
        if let Some(epz) = found {
            let status = epz.status_mut();
            *status = EventsZoneStatus::Completed
        } else {
            println!("Zone not found {:?}", zone.id());
        }
    }
}
