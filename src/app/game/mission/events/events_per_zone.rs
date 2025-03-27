use crate::app::app_context::AppContext;
use crate::app::common::v_screen::VScreen;
use crate::app::game::mission::enemies::Enemies;
use crate::app::game::mission::events::events_icon::EventIcon;
use crate::app::game::mission::map::zone::Zone;
use pd::graphics::bitmap::api::Cache;
use pd::graphics::bitmap::Bitmap;

pub(super) struct EventsPerZone {
    zone: Zone,
    status: Status,
}

enum Status {
    Hidden,
    Shown(EventIcon),
    Triggered,
}

impl EventsPerZone {
    pub(super) fn new(zone: Zone) -> Self {
        Self {
            zone,
            status: Status::Hidden,
        }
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
            Status::Hidden => {
                self.check_if_reveal(enemies, app_ctx);
            }
            Status::Shown(icon) => {
                icon.update(question, dot, v_screen, app_ctx);
            }
            Status::Triggered => {}
        }
    }

    fn check_if_reveal(&mut self, enemies: &Enemies, app_ctx: &mut AppContext) {
        let enemies = enemies.enemies_per_zone(self.zone.id());
        if let Some(enemies) = enemies {
            if !(enemies.is_empty()) {
                // some enemies are alive, still hidden
                return;
            }
        } else {
            println!("Zone not found for events {:?}", self.zone.id());
        }

        let position = self.zone.get_random_position(app_ctx.random());
        println!("Reveal in {:?}", position);
        self.status = Status::Shown(EventIcon::new(position));
    }
}
