mod qte_per_zone;

use crate::app::app_context::AppContext;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::event::Event;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::event_qte::qte_per_zone::QtePerZone;
use crate::app::game::encounter::events_view::events_zone_status::EventsZoneStatus;
use crate::app::game::encounter::map::zone::zone_id::ZoneId;
use crate::app::game::encounter::map::zone::Zone;
use crate::app::game::encounter::map::Map;
use crate::utils::SimpleRand;
use alloc::vec;
use alloc::vec::Vec;
use pd::graphics::bitmap;
use pd::graphics::bitmap::Bitmap;

pub struct EventsQte {
    exclamation: Bitmap<bitmap::api::Cache>,
    dot: Bitmap<bitmap::api::Cache>,
    events: Vec<QtePerZone>,
}

impl EventsQte {
    pub(super) fn new(map: &Map) -> Self {
        let exclamation =
            Bitmap::<bitmap::api::Cache>::load("assets/img/icons/events/exclamation_dotles")
                .expect("question_dotles");
        let dot = Bitmap::<bitmap::api::Cache>::load("assets/img/icons/events/dot").expect("dot");

        let mut zones = vec![];
        for zone in map.enemies_zones() {
            zones.push(QtePerZone::new(*zone))
        }

        Self {
            exclamation,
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
        for per_zone in self.events.iter_mut() {
            let zone_id = per_zone.zone().id();
            let status = per_zone.status_mut();
            match status {
                EventsZoneStatus::Shown(_) => {
                    if let Some(enemies) = enemies.enemies_per_zone(zone_id) {
                        if enemies.is_empty() {
                            *status = EventsZoneStatus::Completed
                        }
                    }
                }
                _ => {}
            }

            per_zone.update(&self.exclamation, &self.dot, v_screen, app_ctx);
        }
    }

    pub(crate) fn try_trigger(&mut self, zone: ZoneId, pos: Position, random: &mut SimpleRand) {
        for event in &mut self.events {
            if event.zone().id() == zone {
                event.roll_to_reveal(pos, random);
            }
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
