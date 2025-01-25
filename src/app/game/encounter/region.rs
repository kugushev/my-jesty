use crate::app::app_context::AppContext;
use crate::app::common::Position;
use alloc::vec;
use alloc::vec::Vec;
use core::ffi::c_float;

pub struct Region {
    poi: Vec<Position>,
}

impl Region {
    pub fn new(app_ctx: &mut AppContext) -> Self {
        const MAP_PADDING: i32 = 10;
        const MAP_WIDTH: i32 = 400;
        const MAP_HEIGHT: i32 = 240;
        const POI_COUNT: usize = 6;

        let mut poi = vec![];
        for _ in 0..POI_COUNT {
            let rand_x = app_ctx.random().next();
            let rand_y = app_ctx.random().next();

            let x = ((rand_x % (MAP_WIDTH - (MAP_PADDING * 2))) + MAP_PADDING) as c_float;
            let y = ((rand_y % (MAP_HEIGHT - (MAP_PADDING * 2))) + MAP_PADDING) as c_float;
            poi.push(Position { x, y });
        }

        Self { poi }
    }

    pub fn items(&self) -> &Vec<Position> {
        &self.poi
    }
}
