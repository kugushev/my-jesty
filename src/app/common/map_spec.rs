use crate::app::common::position::Position;
use crate::app::common::v_screen::{MAP_PADDING, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::utils::SimpleRand;

#[derive(Copy, Clone, Debug)]
pub struct MapSpec(i32, f32);

impl MapSpec {
    pub fn new(height_screens: i32) -> MapSpec {
        let height_screens_f32 = height_screens as f32;
        Self(
            height_screens * (SCREEN_HEIGHT as i32),
            height_screens_f32 * SCREEN_HEIGHT,
        )
    }

    pub fn height(&self) -> i32 {
        self.0
    }

    pub fn start(&self) -> f32 {
        0.0
    }

    pub fn end(&self) -> f32 {
        self.1
    }

    pub fn get_random_position(&self, random: &mut SimpleRand) -> Position {
        let x = random.next_range(MAP_PADDING, SCREEN_WIDTH as i32 - MAP_PADDING);
        let y = random.next_range(0, self.height());
        Position::new(x as f32, y as f32, *self)
    }
}
