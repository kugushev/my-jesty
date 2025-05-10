use crate::app::common::position::Position;
use crate::app::common::v_screen::{MAP_PADDING, SCREEN_HEIGHT, SCREEN_WIDTH, SCREEN_WIDTH_CLIPPED_I32};
use crate::app::game::encounter::map::zone::zone_id::ZoneId;
use crate::utils::SimpleRand;
use micromath::F32Ext;
use crate::app::game::core::level::Level;

#[derive(Copy, Clone, Debug)]
pub struct MapSpec {
    zones: i32,
    height: i32,
    end: f32,
    start_level: Level
}

const ZONE_HEIGHT: f32 = SCREEN_HEIGHT;

impl MapSpec {
    pub fn new(zones: i32, level: Level) -> MapSpec {
        Self {
            zones,
            height: zones * (ZONE_HEIGHT as i32),
            end: zones as f32 * ZONE_HEIGHT,
            start_level: level
        }
    }

    pub fn zones(&self) -> i32 {
        self.zones
    }

    pub fn get_zone_id(&self, y: f32) -> ZoneId {
        let y_aligned = y % self.end;
        let idx = (y_aligned / ZONE_HEIGHT).floor() as i32;
        ZoneId::new(idx)
    }

    pub fn get_zone_level(&self, id: ZoneId) -> Level {
        let idx = id.location_idx();

        if idx == 0 {
            return self.start_level;
        }

        let mid = self.zones / 2;
        let value = if idx <= mid {
            self.start_level.value() + idx as u32
        }
        else {
            self.start_level.value() + (self.zones - idx) as u32
        };

        Level::new(value)
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn start(&self) -> f32 {
        0.0
    }

    pub fn end(&self) -> f32 {
        self.end
    }

    pub fn get_random_position(&self, random: &mut SimpleRand) -> Position {
        let x = self.get_random_x(random);
        let y = self.get_random_y(random);
        Position::new(x, y, *self)
    }

    pub fn get_random_x(&self, random: &mut SimpleRand) -> f32 {
        random.next_range(MAP_PADDING, SCREEN_WIDTH_CLIPPED_I32 - MAP_PADDING) as f32
    }

    pub fn get_random_y(&self, random: &mut SimpleRand) -> f32 {
        random.next_range(0, self.height()) as f32
    }
}
