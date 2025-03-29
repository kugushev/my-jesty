pub mod zone_id;
pub mod zone_level;

use crate::app::campaign::CampaignMissionZone;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::position::Position;
use crate::app::common::v_screen::SCREEN_HEIGHT;
use crate::app::game::mission::map::zone::zone_id::ZoneId;
use crate::app::game::mission::map::zone::zone_level::ZoneLevel;
use crate::utils::SimpleRand;

#[derive(Copy, Clone, Debug)]
pub struct Zone {
    id: ZoneId,
    map_spec: MapSpec,
    level: ZoneLevel,
    units: i32,
    y_start: f32,
    y_end: f32,
}

impl Zone {
    pub(super) fn new(map_spec: MapSpec, idx: usize, level: ZoneLevel, units: i32) -> Self {
        let y_start = idx as f32 * SCREEN_HEIGHT;
        let y_end = y_start + SCREEN_HEIGHT;

        Self {
            id: ZoneId::new(idx as i32),
            map_spec,
            level,
            units,
            y_start,
            y_end,
        }
    }

    pub fn id(&self) -> ZoneId {
        self.id
    }

    pub fn level(&self) -> ZoneLevel {
        self.level
    }

    pub fn units(&self) -> i32 {
        self.units
    }

    pub fn get_random_position(&self, random: &mut SimpleRand) -> Position {
        let rand_x = self.map_spec.get_random_x(random);
        let rand_y = random.next_range(self.y_start as i32, self.y_end as i32);
        Position::new(rand_x, rand_y as f32, self.map_spec)
    }

    pub fn is_in_zone(&self, position: Position) -> bool {
        self.y_start <= position.y() && position.y() <= self.y_end
    }
}
