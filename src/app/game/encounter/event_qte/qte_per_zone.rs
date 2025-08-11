use crate::app::app_context::AppContext;
use crate::app::common::v_screen::VScreen;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::events_view::events_icon::EventIcon;
use crate::app::game::encounter::events_view::events_zone_status::EventsZoneStatus;
use crate::app::game::encounter::map::zone::Zone;
use crate::utils::SimpleRand;
use pd::graphics::bitmap::api::Cache;
use pd::graphics::bitmap::Bitmap;
use crate::app::common::position::Position;

pub struct QtePerZone {
    zone: Zone,
    status: EventsZoneStatus,
}

impl QtePerZone {
    pub fn new(zone: Zone) -> Self {
        Self {
            zone,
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

    pub(crate) fn update(
        &mut self,
        question: &Bitmap<Cache>,
        dot: &Bitmap<Cache>,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
    ) {
        match &mut self.status {
            EventsZoneStatus::Hidden => {}
            EventsZoneStatus::Shown(icon) => {
                icon.update(question, dot, v_screen, app_ctx);
            }
            EventsZoneStatus::Completed => {}
        }
    }

    pub(super) fn roll_to_reveal(&mut self, position: Position, random: &mut SimpleRand) {
        if !matches!(self.status, EventsZoneStatus::Hidden) { 
            return;
        }

        if random.toss_coin() {
            return;
        }
        
        self.status = EventsZoneStatus::Shown(EventIcon::new(position));
    }
}
