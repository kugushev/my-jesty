use crate::app::app_context::AppContext;
use crate::app::game::encounter::position::Position;
use alloc::vec;
use alloc::vec::Vec;

pub struct Region {
    poi: Vec<Position>,
}

impl Region {
    pub fn new(app_ctx: &mut AppContext) -> Self {
        const MAP_PADDING: i32 = 10;
        const MAP_WIDTH: i32 = 400;
        const MAP_HEIGHT: i32 = 240;
        const POI_COUNT: usize = 5;

        let mut poi = vec![];
        for _ in 0..POI_COUNT {
            let rand_x = app_ctx.random().next();
            let rand_y = app_ctx.random().next();

            let x = (rand_x % (MAP_WIDTH - (MAP_PADDING * 2))) + MAP_PADDING;
            let y = (rand_y % (MAP_HEIGHT - (MAP_PADDING * 2))) + MAP_PADDING;
            poi.push(Position { x, y });
        }

        Self { poi }
    }

    pub fn items(&self) -> &Vec<Position> {
        &self.poi
    }
}
