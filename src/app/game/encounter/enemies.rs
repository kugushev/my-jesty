pub mod enemy;

use crate::app::app_context::AppContext;
use crate::app::campaign::enemy_kind::EnemyKind;
use crate::app::campaign::location_kind::LocationKind;
use crate::app::common::v_screen::VScreen;
use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::encounter::drops::Drops;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::enemy::Enemy;
use crate::app::game::encounter::event_qte::EventsQte;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::map::zone::zone_id::ZoneId;
use crate::app::game::encounter::map::zone::Zone;
use crate::app::game::encounter::map::Map;
use crate::app::game::encounter::npc::NpcBound;
use crate::app::game::game_context::GameContext;
use alloc::vec;
use alloc::vec::Vec;

pub struct Enemies {
    enemies_zones: Vec<ZoneId>,
    enemies_per_zones: Vec<Vec<Enemy>>,
}

impl Enemies {
    pub fn new(map: &Map, app_ctx: &mut AppContext, context: &EncounterContext) -> Enemies {
        let enemies_zones = map.enemies_zones().iter().map(|z| z.id()).collect();
        let mut enemies_per_zones = vec![];

        for zone in map.enemies_zones() {
            let enemies = spawn_enemies(app_ctx, context, zone);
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

    pub fn enemies_per_zone_mut(&mut self, zone_id: ZoneId) -> Option<&mut [Enemy]> {
        let index = self.enemies_zones.iter().position(|z| *z == zone_id)?;
        let enemies = self.enemies_per_zones.get_mut(index)?;
        Some(enemies.as_mut_slice())
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        heroes: &mut Heroes,
        drops: &mut Drops,
        qte: &mut EventsQte,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext,
    ) {
        for enemies_per_zone in &mut self.enemies_per_zones {
            let mut i = 0;
            let mut dead = vec![];
            for enemy in enemies_per_zone.iter_mut() {
                enemy.update(v_screen, heroes, app_ctx, game_ctx, enc_ctx);
                if enemy.character().state().is_dead() {
                    // spawn drop at enemy position with some chance
                    let pos = enemy.character().position();
                    let dropped = drops.spawn_random_at(pos, app_ctx.random());
                    if !dropped {
                        qte.try_trigger(pos.zone(), pos, app_ctx.random());
                    }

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

fn spawn_enemies(app_ctx: &mut AppContext, context: &EncounterContext, zone: &Zone) -> Vec<Enemy> {
    let location = context.get_location(*zone);
    let location = match location {
        None => {
            println!("No location found for zone {:?}", zone);
            return vec![];
        }
        Some(l) => l,
    };

    if matches!(location.kind(), LocationKind::Home) {
        return vec![];
    }

    let mut enemies = vec![];

    for enemy_in_location in location.enemies() {
        let class = match enemy_in_location.kind() {
            EnemyKind::Orc => CharacterClass::Orc,
            EnemyKind::Goblin => CharacterClass::Goblin,
            EnemyKind::Hag => CharacterClass::Hag,
            EnemyKind::Blackguard => CharacterClass::Blackguard,
            EnemyKind::Daemon => CharacterClass::Demon,
            EnemyKind::Drow => CharacterClass::Drow,
            EnemyKind::Wrath => CharacterClass::Wrath,
        };

        for _ in 0..enemy_in_location.count() {
            let random = app_ctx.random();
            let position = zone.get_random_position(random);
            let bound = NpcBound::Zone(*zone);
            let level = zone.spec().get_zone_level(zone.id());
            let enemy = Enemy::new(class, position, bound, level, random);
            enemies.push(enemy);
        }
    }

    enemies
}
