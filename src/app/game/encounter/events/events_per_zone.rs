use crate::app::app_context::AppContext;
use crate::app::common::v_screen::VScreen;
use crate::app::event::Event;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::events::events_icon::EventIcon;
use crate::app::game::encounter::events::events_zone_status::EventsZoneStatus;
use crate::app::game::encounter::map::zone::Zone;
use pd::graphics::bitmap::api::Cache;
use pd::graphics::bitmap::Bitmap;

pub struct EventsPerZone {
    zone: Zone,
    status: EventsZoneStatus,
    event: Event,
}

impl EventsPerZone {
    pub(super) fn new(zone: Zone, event: Event) -> Self {
        Self {
            zone,
            event,
            status: EventsZoneStatus::Hidden,
        }
    }

    pub fn zone(&self) -> &Zone {
        &self.zone
    }

    pub fn status(&self) -> &EventsZoneStatus {
        &self.status
    }

    pub fn status_mut(&mut self) -> &mut EventsZoneStatus {
        &mut self.status
    }

    pub fn event(&self) -> &Event {
        &self.event
    }

    pub(crate) fn update(
        &mut self,
        enemies: &Enemies,
        question: &Bitmap<Cache>,
        dot: &Bitmap<Cache>,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
    ) {
        match &mut self.status {
            EventsZoneStatus::Hidden => {
                self.check_if_reveal(enemies, app_ctx);
            }
            EventsZoneStatus::Shown(icon) => {
                icon.update(question, dot, v_screen, app_ctx);
            }
            EventsZoneStatus::Completed => {}
        }
    }

    fn check_if_reveal(&mut self, enemies: &Enemies, app_ctx: &mut AppContext) {
        let enemies = enemies.enemies_per_zone(self.zone.id());
        if let Some(enemies) = enemies {
            if !enemies.is_empty() {
                // some enemies are alive, still hidden
                return;
            }
        } else {
            println!("Zone not found for events {:?}", self.zone.id());
        }

        let position = self.zone.get_random_position(app_ctx.random());
        println!("Reveal in {:?}", position);
        self.status = EventsZoneStatus::Shown(EventIcon::new(position));
    }
}
