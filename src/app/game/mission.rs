mod enemies;
mod foliages;
mod map;
mod player_squad;

use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::VScreen;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::enemies::Enemies;
use crate::app::game::mission::map::Map;
use crate::app::game::mission::player_squad::PlayerSquad;
use pd::sprite::update_and_draw_sprites;

pub struct Encounter {
    v_screen: VScreen,
    map: Map,
    player_squad: PlayerSquad,
    enemies: Enemies,
}

impl Encounter {
    pub(super) fn new(app_ctx: &mut AppContext, game_ctx: &mut GameContext) -> Self {
        let map_spec = MapSpec::new(2);
        Self {
            v_screen: VScreen::new(map_spec),
            map: Map::new(map_spec, app_ctx, game_ctx),
            player_squad: PlayerSquad::new(map_spec, app_ctx, game_ctx),
            enemies: Enemies::new(map_spec, app_ctx, game_ctx),
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        self.v_screen.update();
        self.map.update(&self.v_screen, app_ctx, game_ctx);
        self.player_squad
            .update(&self.v_screen, &mut self.enemies, app_ctx, game_ctx);
        self.enemies
            .update(&self.v_screen, &mut self.player_squad, app_ctx, game_ctx);

        update_and_draw_sprites();
    }
}
