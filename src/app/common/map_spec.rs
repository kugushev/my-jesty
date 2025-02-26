use crate::app::common::position::Position;
use crate::app::common::v_screen::{MAP_PADDING, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::utils::SimpleRand;
use core::ffi::c_int;

#[derive(Copy, Clone, Debug)]
pub struct MapSpec {
    zones: i32,
    height: i32,
    end: f32,
}

impl MapSpec {
    pub fn new(zones: i32) -> MapSpec {
        Self {
            zones,
            height: zones * (SCREEN_HEIGHT as i32),
            end: zones as f32 * SCREEN_HEIGHT,
        }
    }

    pub fn zones(&self) -> i32 {
        self.zones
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
        random.next_range(MAP_PADDING, SCREEN_WIDTH as i32 - MAP_PADDING) as f32
    }

    pub fn get_random_y(&self, random: &mut SimpleRand) -> f32 {
        random.next_range(0, self.height()) as f32
    }
}
