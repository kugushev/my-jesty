use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::VScreen;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::foliages::Foliages;

pub struct Map {
    foliages: Foliages,
}

impl Map {
    pub fn new(map_spec: MapSpec, app_ctx: &mut AppContext, game_ctx: &mut GameContext) -> Self {
        // const MAP_PADDING: i32 = 10;
        // const SCREEN_WIDTH: i32 = 400;
        // const SCREEN_HEIGHT: i32 = 240;
        // const POI_COUNT: usize = 6;
        //
        // let mut poi = vec![];
        // for _ in 0..POI_COUNT {
        //     let rand_x = app_ctx.random().next();
        //     let rand_y = app_ctx.random().next();
        //
        //     let height = height_screens * SCREEN_HEIGHT;
        //
        //     let x = ((rand_x % (SCREEN_WIDTH - (MAP_PADDING * 2))) + MAP_PADDING) as c_float;
        //     let y = ((rand_y % (height - (MAP_PADDING * 2))) + MAP_PADDING) as c_float;
        //     poi.push(Position { x, y });
        // }

        // Self { foliages: Foliages::new(app_ctx, game_ctx) }
        Self {
            foliages: Foliages::new(map_spec, app_ctx, game_ctx),
        }
    }

    pub fn update(
        &mut self,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        self.foliages.update(v_screen, app_ctx, game_ctx);
    }
}
