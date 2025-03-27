mod events_icon;
pub mod events_menu;
mod events_per_zone;

use crate::app::app_context::AppContext;
use crate::app::campaign::CampaignMission;
use crate::app::common::v_screen::VScreen;
use crate::app::game::mission::enemies::Enemies;
use crate::app::game::mission::events::events_per_zone::EventsPerZone;
use crate::app::game::mission::map::Map;
use alloc::vec::Vec;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::{bitmap, BitmapFlipExt};

pub struct MissionEvents {
    mission: CampaignMission,
    question: Bitmap<bitmap::api::Cache>,
    dot: Bitmap<bitmap::api::Cache>,
    zones: Vec<EventsPerZone>,
}

impl MissionEvents {
    pub fn new(mission: CampaignMission, map: &Map) -> Self {
        let question =
            Bitmap::<bitmap::api::Cache>::load("assets/img/icons/events/question_dotles")
                .expect("question_dotles");
        let dot = Bitmap::<bitmap::api::Cache>::load("assets/img/icons/events/dot").expect("dot");

        let zones = map
            .enemies_zones()
            .iter()
            .map(|z| EventsPerZone::new(z.clone()))
            .collect();

        Self {
            mission,
            question,
            dot,
            zones,
        }
    }

    pub(super) fn update(
        &mut self,
        enemies: &Enemies,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
    ) {
        for eventsPerZone in self.zones.iter_mut() {
            eventsPerZone.update(enemies, &self.question, &self.dot, v_screen, app_ctx);
        }
    }
}
