use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::{MAP_PADDING_F32, SCREEN_WIDTH};
use micromath::vector::F32x2;

#[derive(Copy, Clone, Debug)]
pub struct Position {
    x: f32,
    y: f32,
    map_spec: MapSpec,
}

impl Position {
    pub fn new(x: f32, y: f32, map_spec: MapSpec) -> Self {
        let (x, y) = Self::aligned(x, y, map_spec);

        Position { x, y, map_spec }
    }

    pub fn x(&self) -> f32 {
        self.x
    }
    pub fn y(&self) -> f32 {
        self.y
    }
    pub fn map_spec(&self) -> &MapSpec {
        &self.map_spec
    }

    pub fn vec(&self) -> F32x2 {
        F32x2 {
            x: self.x,
            y: self.y,
        }
    }

    pub fn change(&mut self, x: f32, y: f32) {
        let (x, y) = Self::aligned(x, y, self.map_spec);
        self.x = x;
        self.y = y;
    }

    fn aligned(x: f32, y: f32, map_spec: MapSpec) -> (f32, f32) {
        let new_x = if x < MAP_PADDING_F32 {
            MAP_PADDING_F32
        } else if x > SCREEN_WIDTH - MAP_PADDING_F32 {
            SCREEN_WIDTH - MAP_PADDING_F32
        } else {
            x
        };
        let new_y = if y >= 0.0 {
            y % map_spec.end()
        } else {
            map_spec.end() + y
        };
        (new_x, new_y)
    }
}
