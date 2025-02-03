mod foliages;
mod map;
mod player_squad;

use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::VScreen;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::map::Map;
use crate::app::game::mission::player_squad::PlayerSquad;
use pd::sprite::update_and_draw_sprites;

pub struct Encounter {
    v_screen: VScreen,
    map: Map,
    player_squad: PlayerSquad,
}

impl Encounter {
    pub(super) fn new(app_ctx: &mut AppContext, game_ctx: &mut GameContext) -> Self {
        let height = MapSpec::new(2);

        let map = Map::new(height, app_ctx, game_ctx);

        Self {
            map,
            player_squad: PlayerSquad::new(height, app_ctx, game_ctx),
            v_screen: VScreen::new(height),
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        self.v_screen.update();
        self.map.update(app_ctx, game_ctx);
        self.player_squad.update(&self.v_screen, app_ctx, game_ctx);

        update_and_draw_sprites();
    }
}
