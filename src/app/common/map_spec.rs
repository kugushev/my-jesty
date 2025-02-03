use crate::app::common::v_screen::SCREEN_HEIGHT;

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
}
