use crate::app::app_context::AppContext;
use crate::app::common::math_ex::VectorEx;
use crate::app::common::position::Position;
use crate::app::common::v_screen::{SCREEN_WIDTH, SCREEN_WIDTH_CLIPPED_I32, SCREEN_WIDTH_CLIPPED};
use crate::app::game::core::attack::attack_kind::AttackKind;
use crate::app::game::core::attack::attacker::Attackable;
use crate::app::game::core::character::character_task::CharacterTask;
use crate::app::game::core::character::{Character, MELEE_DISTANCE};
use crate::app::game::game_context::GameContext;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::encounter::heroes::hero::hero_mood::HeroMood;
use crate::app::game::encounter::heroes::hero::Hero;
use crate::app::game::encounter::map::mana_drops::ManaDropDescriptor;
use crate::app::game::encounter::map::Map;
use alloc::vec::Vec;
use core::ops::Mul;
use crate::app::game::encounter::heroes::hero::hero_items::AUTO_HEAL_THRESHOLD;

#[derive(Default)]
pub(super) struct HeroAI {
    crush: Option<Option<HeroID>>,
}

pub(super) enum Decision<'lt_target> {
    Nothing,
    Attack {
        kind: AttackKind,
        target: &'lt_target mut dyn Attackable,
    },
    Move {
        target: Position,
        running: bool,
        mood: HeroMood,
    },
    Collect {
        target: ManaDropDescriptor,
    },
}

impl HeroAI {
    pub(super) fn update(&mut self, _app_ctx: &mut AppContext, _game_ctx: &mut GameContext) {}

    pub(super) fn think<'lt_enemies>(
        &mut self,
        me: &Character,
        others: &Vec<&Hero>,
        enemies: &'lt_enemies mut Enemies,
        map: &mut Map,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) -> Decision<'lt_enemies> {
        if me.state().is_dying() {
            return Decision::Nothing;
        }

        match me.task() {
            CharacterTask::None => self.while_idle(me, others, enemies, map, app_ctx),
            CharacterTask::MoveTo { .. } => self.while_move(me, &others, enemies, map, app_ctx),
            CharacterTask::Attack { .. } => Self::while_attack(me, app_ctx),
        }
    }

    fn while_idle<'lt_enemies>(
        &mut self,
        me: &Character,
        others: &Vec<&Hero>,
        enemies: &'lt_enemies mut Enemies,
        map: &mut Map,
        app_ctx: &mut AppContext,
    ) -> Decision<'lt_enemies> {
        let my_position = me.position();

        if let Some(value) = aggro(me, enemies, app_ctx, my_position) {
            return value;
        }

        if let Some(value) = self.resurrect_ally(others, my_position) {
            return value;
        }

        if let Some(value) = mana_drops(map, my_position) {
            return value;
        }

        if let Some(value) = self.crush_stalking(others, app_ctx, my_position) {
            return value;
        }

        // random walk
        random_walk(app_ctx, my_position)
    }

    fn while_move<'lt_enemies>(
        &mut self,
        me: &Character,
        others: &Vec<&Hero>,
        enemies: &'lt_enemies mut Enemies,
        map: &mut Map,
        app_ctx: &mut AppContext,
    ) -> Decision<'lt_enemies> {
        let my_position = me.position();

        if let Some(value) = aggro(me, enemies, app_ctx, my_position) {
            return value;
        }

        if let Some(value) = mana_drops(map, my_position) {
            return value;
        }

        if let Some(value) = self.crush_stalking(others, app_ctx, my_position) {
            return value;
        }

        // don't interrupt the current moving
        Decision::Nothing
    }

    fn while_attack<'lt_enemies>(
        me: &Character,
        app_ctx: &mut AppContext,
    ) -> Decision<'lt_enemies> {
        if is_healthy(me) {
            Decision::Nothing
        } else {
            flee(app_ctx, me.position())
        }
    }

    fn resurrect_ally<'lt_enemies>(
        &mut self,
        others: &Vec<&Hero>,
        my_position: Position,
    ) -> Option<Decision<'lt_enemies>> {
        for other in others {
            if !other.character().state().is_dead() {
                continue;
            }
            if other.position().is_in_reach(my_position) {
                return Some(Decision::Move {
                    target: other.position(),
                    running: true,
                    mood: HeroMood::Normal,
                });
            }
        }

        None
    }

    fn crush_stalking<'lt_enemies>(
        &mut self,
        others: &Vec<&Hero>,
        app_ctx: &mut AppContext,
        my_position: Position,
    ) -> Option<Decision<'lt_enemies>> {
        let crush = if let Some(crush) = self.crush {
            crush
        } else {
            // init
            self.init_crush(others, app_ctx)
        };

        let crush = crush?;
        let crush = others.iter().find(|other| other.id == crush)?;

        let crush_position = crush.character.position();

        const FRIENDSHIP_AREA: f32 = 100.0;
        if my_position.best_distance(crush_position) > FRIENDSHIP_AREA {
            let target = step_to(my_position, crush_position, 16.0);
            return Some(Decision::Move {
                target,
                running: false,
                mood: HeroMood::Love,
            });
        }

        None
    }

    fn init_crush(&mut self, others: &Vec<&Hero>, app_ctx: &mut AppContext) -> Option<HeroID> {
        let is_standalone = app_ctx.random().next_range(0, 2) == 1;
        let crush = if is_standalone {
            None
        } else {
            let crush = app_ctx.random().next_item(others)?;
            Some(crush.id)
        };
        self.crush = Some(crush);
        crush
    }
}

fn is_healthy(me: &Character) -> bool {
    let state = me.state();
    let hp_left = state.hp() as f32 / state.max_hp() as f32;
    hp_left > AUTO_HEAL_THRESHOLD
}

fn aggro<'lt_enemies>(
    me: &Character,
    enemies: &'lt_enemies mut Enemies,
    app_ctx: &mut AppContext,
    my_position: Position,
) -> Option<Decision<'lt_enemies>> {
    for enemy in enemies.enemies_mut() {
        if enemy.character().state().is_dying() {
            continue;
        }

        let enemy_position = enemy.character().position();
        if !enemy_position.is_in_reach(my_position) {
            continue;
        }

        const REACT_DISTANCE: f32 = 100.0;
        let distance = enemy_position.best_distance(my_position);

        let (target, mood) = if is_healthy(me) {
            (enemy_position, HeroMood::Normal)
        } else {
            let my_point = my_position.vec();
            let to_me = my_point - enemy_position.vec();
            let flee_point = my_point + to_me;
            (
                Position::new(flee_point.x, flee_point.y, *my_position.map_spec()),
                HeroMood::Oops,
            )
        };

        if distance < REACT_DISTANCE {
            return Some(if distance <= MELEE_DISTANCE {
                Decision::Attack {
                    kind: me.state().next_attack_kind(app_ctx.random()),
                    target: enemy,
                }
            } else {
                Decision::Move {
                    target,
                    running: true,
                    mood,
                }
            });
        }
    }
    None
}

fn random_walk<'lt_enemies>(
    app_ctx: &mut AppContext,
    my_position: Position,
) -> Decision<'lt_enemies> {
    let random_position = my_position.map_spec().get_random_position(app_ctx.random());

    let target = step_to(my_position, random_position, SCREEN_WIDTH_CLIPPED);
    Decision::Move {
        target,
        running: false,
        mood: HeroMood::Normal,
    }
}

fn mana_drops<'lt_enemies>(map: &mut Map, my_position: Position) -> Option<Decision<'lt_enemies>> {
    let mana_drops = map.mana_drops_mut();
    if let Some((drop, distance)) = mana_drops.find_nearest(my_position) {
        const MANA_DROPS_REACTION: f32 = 400.0;
        const MANA_COLLECTION_DISTANCE: f32 = 16.0;
        if distance < MANA_COLLECTION_DISTANCE {
            return Some(Decision::Collect { target: drop });
        } else if distance < MANA_DROPS_REACTION {
            return Some(Decision::Move {
                target: drop.position(),
                running: false,
                mood: HeroMood::Searching,
            });
        }
    }
    None
}

fn flee<'lt_enemies>(app_ctx: &mut AppContext, my_position: Position) -> Decision<'lt_enemies> {
    let random_position = my_position.map_spec().get_random_position(app_ctx.random());

    let target = step_to(my_position, random_position, SCREEN_WIDTH_CLIPPED);
    Decision::Move {
        target,
        running: true,
        mood: HeroMood::Oops,
    }
}

fn step_to(from: Position, to: Position, step_size: f32) -> Position {
    let direction = from.best_direction(to);
    let step = direction.normalized().mul(step_size);
    let target = from.vec() + step;

    Position::new(target.x, target.y, *from.map_spec())
}
