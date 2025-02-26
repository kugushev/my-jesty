use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::math_ex::VectorEx;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::character::character_task::CharacterTask;
use crate::app::game::character::{Character, MELEE_DISTANCE};
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::enemies::enemy::Enemy;
use crate::app::game::mission::enemies::Enemies;
use crate::app::game::mission::player_squad::hero_id::HeroID;
use alloc::vec::Vec;
use core::ops::Mul;
use micromath::vector::{F32x2, Vector};

pub(super) struct Hero {
    id: HeroID,
    character: Character,
}

impl Hero {
    pub(super) fn new(id: HeroID, class: CharacterClass, start_position: Position) -> Self {
        let character = Character::new(class, start_position);
        Self { id, character }
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        enemies: &mut Enemies,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        others: Vec<&Hero>,
    ) {
        let current_task = self.character.task();
        if matches!(current_task, CharacterTask::None) {
            self.while_idle(v_screen, app_ctx, &others);
        } else if matches!(current_task, CharacterTask::MoveTo { .. }) {
            self.while_move(enemies, app_ctx, &others);
        }

        self.character.update(v_screen, app_ctx, game_ctx);
    }

    fn while_idle(&mut self, v_screen: &VScreen, app_ctx: &mut AppContext, others: &Vec<&Hero>) {
        let another = app_ctx.random().next_item(&others);

        let my_point = self.character.position().vec();

        if let Some(another) = another {
            // let's make all "friends"
            let friend_point = another.character.position().vec();

            const FRIENDSHIP_AREA: f32 = 300.0;
            if my_point.distance(friend_point) > FRIENDSHIP_AREA {
                let target = step_to(my_point, friend_point, v_screen.map_spec());
                self.character.set_task(CharacterTask::MoveTo {
                    target,
                    running: false,
                });
                return;
            }
        }

        // random walk
        let random_point = v_screen.map_spec().get_random_position(app_ctx.random());
        let target = step_to(my_point, random_point.vec(), v_screen.map_spec());
        self.character.set_task(CharacterTask::MoveTo {
            target,
            running: false,
        })
    }

    fn while_move(&mut self, enemies: &mut Enemies, app_ctx: &mut AppContext, others: &Vec<&Hero>) {
        let my_position = self.character.position().vec();

        for enemy in enemies.enemies() {
            const AGGRO_DISTANCE: f32 = 100.0;
            let enemy_position = enemy.character().position();
            let distance = enemy_position.vec().distance(my_position);
            if distance < AGGRO_DISTANCE {
                if distance <= MELEE_DISTANCE {
                    self.do_attack(enemy, app_ctx);
                } else {
                    self.character.set_task(CharacterTask::MoveTo {
                        target: enemy_position,
                        running: true,
                    })
                }
                return;
            }
        }

        // todo: add "is my crush in vicinity" check
    }

    fn do_attack(&mut self, enemy: &mut Enemy, app_ctx: &mut AppContext) {
        let damage = self.character.state().get_damage(app_ctx.random());

        let attack_task = CharacterTask::attack(damage.kind(), enemy.character().position());
        self.character.set_task(attack_task);

        enemy.character().state().apply_damage(damage);
    }
}

fn step_to(from: F32x2, to: F32x2, map_spec: MapSpec) -> Position {
    let direction = to - from;
    const STEP_SIZE: f32 = 100.0;
    let step = direction.normalized().mul(STEP_SIZE);
    let target = from + step;

    Position::new(target.x, target.y, map_spec)
}
