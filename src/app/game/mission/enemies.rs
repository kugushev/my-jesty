pub mod enemy;

use crate::app::app_context::AppContext;
use crate::app::common::v_screen::VScreen;
use crate::app::game::common::character::character_class::CharacterClass;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::enemies::enemy::Enemy;
use crate::app::game::mission::heroes::Heroes;
use crate::app::game::mission::map::zone::zone_id::ZoneId;
use crate::app::game::mission::map::zone::zone_level::ZoneLevel;
use crate::app::game::mission::map::Map;
use crate::app::game::mission::npc::NpcBound;
use alloc::vec;
use alloc::vec::Vec;

pub struct Enemies {
    enemies_zones: Vec<ZoneId>,
    enemies_per_zones: Vec<Vec<Enemy>>,
}

impl Enemies {
    pub fn new(map: &Map, app_ctx: &mut AppContext) -> Enemies {
        let enemies_zones = map.enemies_zones().map(|z| z.id()).collect();
        let mut enemies_per_zones = vec![];

        for zone in map.enemies_zones() {
            let class = match zone.level() {
                ZoneLevel::Home => {
                    println!("Error: home zone found in enemies zones");
                    enemies_per_zones.push(vec![]);
                    continue;
                }
                ZoneLevel::Level1 => CharacterClass::Goblin,
                ZoneLevel::Level2 => CharacterClass::Orc,
                ZoneLevel::Level3 => CharacterClass::DarkKnight,
            };

            let mut enemies = vec![];
            for _ in 0..zone.units() {
                let position = zone.get_random_position(app_ctx.random());
                let bound = NpcBound::Zone(zone);
                let enemy = Enemy::new(class, position, bound);
                enemies.push(enemy);
            }
            enemies_per_zones.push(enemies);
        }

        Self {
            enemies_per_zones,
            enemies_zones,
        }
    }

    pub fn enemies(&self) -> impl Iterator<Item = &Enemy> {
        self.enemies_per_zones.iter().flat_map(|zones| zones)
    }

    pub fn enemies_mut(&mut self) -> impl Iterator<Item = &mut Enemy> {
        self.enemies_per_zones.iter_mut().flat_map(|zones| zones)
    }

    pub fn enemies_per_zone(&self, zone_id: ZoneId) -> Option<&[Enemy]> {
        let index = self.enemies_zones.iter().position(|z| *z == zone_id)?;
        let enemies = self.enemies_per_zones.get(index)?;
        Some(enemies.as_slice())
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        heroes: &mut Heroes,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        for enemies_per_zone in &mut self.enemies_per_zones {
            let mut i = 0;
            let mut dead = vec![];
            for enemy in enemies_per_zone.iter_mut() {
                enemy.update(v_screen, heroes, app_ctx, game_ctx);
                if enemy.character().state().is_dead() {
                    dead.push(i)
                }
                i += 1;
            }

            for idx in dead.iter().rev() {
                if enemies_per_zone.len() > *idx {
                    enemies_per_zone.remove(*idx);
                } else {
                    println!("Can't delete dead {} in {}", idx, enemies_per_zone.len())
                }
            }
        }
    }
}
