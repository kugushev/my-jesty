use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::SCREEN_WIDTH;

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

    pub fn change(&mut self, x: f32, y: f32) {
        let (x, y) = Self::aligned(x, y, self.map_spec);
        self.x = x;
        self.y = y;
    }

    fn aligned(x: f32, y: f32, map_spec: MapSpec) -> (f32, f32) {
        let new_x = if x >= 0.0 {
            x % SCREEN_WIDTH
        } else {
            SCREEN_WIDTH + x
        };
        let new_y = if y >= 0.0 {
            y % map_spec.end()
        } else {
            map_spec.end() + y
        };
        (new_x, new_y)
    }
}
