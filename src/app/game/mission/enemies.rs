pub mod enemy;

use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::VScreen;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::enemies::enemy::Enemy;
use crate::app::game::mission::map::Map;
use crate::app::game::mission::npc::NpcBound;
use crate::app::game::mission::player_squad::PlayerSquad;
use alloc::vec;
use alloc::vec::Vec;
use core::slice::{Iter, IterMut};

pub struct Enemies {
    enemies: Vec<Enemy>,
}

impl Enemies {
    pub fn new(map: &Map, app_ctx: &mut AppContext, _game_ctx: &mut GameContext) -> Enemies {
        const COUNT_PER_ZONE: i32 = 4;

        let mut enemies = vec![];

        for zone in map.enemies_zones() {
            for _ in 0..COUNT_PER_ZONE {
                let position = zone.get_random_position(app_ctx.random());
                let bound = NpcBound::Zone(*zone);
                let enemy = Enemy::new(CharacterClass::Orc, position, bound);
                enemies.push(enemy);
            }
        }

        Self { enemies }
    }

    pub fn enemies(&mut self) -> IterMut<Enemy> {
        self.enemies.iter_mut()
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        player_squad: &mut PlayerSquad,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        let mut dead = vec![];
        let mut i = 0;
        for enemy in &mut self.enemies {
            enemy.update(v_screen, player_squad, app_ctx, game_ctx);
            if enemy.character().state().is_dead() {
                dead.push(i)
            }
            i += 1;
        }

        for idx in dead {
            self.enemies.remove(idx);
        }
    }
}
