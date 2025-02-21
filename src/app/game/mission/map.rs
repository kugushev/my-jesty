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
