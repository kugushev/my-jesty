use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::math_ex::VectorEx;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::attack::attack_kind::AttackKind;
use crate::app::game::attack::attacker::Attackable;
use crate::app::game::character::character_task::CharacterTask;
use crate::app::game::character::{Character, MELEE_DISTANCE};
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::enemies::Enemies;
use crate::app::game::mission::player_squad::hero::Hero;
use alloc::vec::Vec;
use core::ops::Mul;
use micromath::vector::{F32x2, Vector};

#[derive(Default)]
pub(super) struct HeroAI;

pub(super) enum Decision<'lt_target> {
    Nothing,
    Attack {
        kind: AttackKind,
        target: &'lt_target mut dyn Attackable,
    },
    Move {
        target: Position,
        running: bool,
    },
}

impl HeroAI {
    pub(super) fn think<'lt_enemies>(
        &mut self,
        me: &Character,
        others: Vec<&Hero>,
        v_screen: &VScreen,
        enemies: &'lt_enemies mut Enemies,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) -> Decision<'lt_enemies> {
        match me.task() {
            CharacterTask::None => HeroAI::while_idle(me, others, v_screen, app_ctx),
            CharacterTask::MoveTo { .. } => HeroAI::while_move(me, &others, enemies, app_ctx),
            CharacterTask::Attack { .. } => Decision::Nothing,
        }
    }

    fn while_idle<'lt_enemies>(
        me: &Character,
        others: Vec<&Hero>,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
    ) -> Decision<'lt_enemies> {
        let another = app_ctx.random().next_item(&others);

        let my_point = me.position().vec();

        if let Some(another) = another {
            // let's make all "friends"
            let friend_point = another.character.position().vec();

            const FRIENDSHIP_AREA: f32 = 300.0;
            if my_point.distance(friend_point) > FRIENDSHIP_AREA {
                let target = step_to(my_point, friend_point, v_screen.map_spec());
                return Decision::Move {
                    target,
                    running: false,
                };
            }
        }

        // random walk
        let random_point = v_screen.map_spec().get_random_position(app_ctx.random());
        let target = step_to(my_point, random_point.vec(), v_screen.map_spec());
        Decision::Move {
            target,
            running: false,
        }
    }

    fn while_move<'lt_enemies>(
        me: &Character,
        _others: &Vec<&Hero>,
        enemies: &'lt_enemies mut Enemies,
        app_ctx: &mut AppContext,
    ) -> Decision<'lt_enemies> {
        let my_position = me.position().vec();

        for enemy in enemies.enemies() {
            const AGGRO_DISTANCE: f32 = 100.0;
            let enemy_position = enemy.character().position();
            let distance = enemy_position.vec().distance(my_position);
            if distance < AGGRO_DISTANCE {
                return if distance <= MELEE_DISTANCE {
                    Decision::Attack {
                        kind: me.state().next_attack_kind(app_ctx.random()),
                        target: enemy,
                    }
                } else {
                    Decision::Move {
                        target: enemy_position,
                        running: true,
                    }
                };
            }
        }

        Decision::Nothing

        // todo: add "is my crush in vicinity" check
    }
}

fn step_to(from: F32x2, to: F32x2, map_spec: MapSpec) -> Position {
    let direction = to - from;
    const STEP_SIZE: f32 = 100.0;
    let step = direction.normalized().mul(STEP_SIZE);
    let target = from + step;

    Position::new(target.x, target.y, map_spec)
}
