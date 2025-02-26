use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::position::Position;
use crate::app::common::v_screen::{MAP_PADDING, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::app::game::mission::player_squad::hero_id::HeroID;
use crate::utils::SimpleRand;

#[derive(Copy, Clone, Debug)]
pub struct Zone {
    map_spec: MapSpec,
    y_start: f32,
    y_end: f32,
}

impl Zone {
    pub(super) fn new(map_spec: MapSpec, idx: i32) -> Self {
        let y_start = idx as f32 * SCREEN_HEIGHT;
        let y_end = y_start + SCREEN_HEIGHT;
        
        Self {
            map_spec,
            y_start,
            y_end,
        }
    }

    pub fn get_random_position(&self, random: &mut SimpleRand) -> Position {
        let rand_x = self.map_spec.get_random_x(random);
        let rand_y = random.next_range(self.y_start as i32, self.y_end as i32);
        Position::new(rand_x, rand_y as f32, self.map_spec)
    }
}
