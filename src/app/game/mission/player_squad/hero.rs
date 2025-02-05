use crate::app::app_context::AppContext;
use crate::app::common::position::Position;
use crate::app::common::v_screen::{VScreen, MAP_PADDING, SCREEN_WIDTH};
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::character::character_task::CharacterTask;
use crate::app::game::character::{Character, MELEE_DISTANCE};
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::enemies::Enemies;
use micromath::vector::Vector;

pub(super) struct Hero {
    character: Character,
}

impl Hero {
    pub(super) fn new(class: CharacterClass, start_position: Position) -> Self {
        let character = Character::new(class, start_position);
        Self { character }
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        enemies: &mut Enemies,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        let current_task = self.character.task();
        if matches!(current_task, CharacterTask::None) {
            // random walk
            let position = v_screen.map_spec().get_random_position(app_ctx.random());
            self.character.set_task(CharacterTask::MoveTo {
                target: position,
                running: false,
            })
        } else if matches!(current_task, CharacterTask::MoveTo { .. }) {
            let my_position = self.character.position().vec();

            for enemy in enemies.enemies() {
                const AGGRO_DISTANCE: f32 = 100.0;
                let enemy_position = enemy.character().position();
                let distance = enemy_position.vec().distance(my_position);
                if distance < AGGRO_DISTANCE {
                    if distance <= MELEE_DISTANCE {
                        self.character.set_task(CharacterTask::attack(enemy_position));
                        enemy.apply_damage();
                    } else {
                        self.character.set_task(CharacterTask::MoveTo {
                            target: enemy_position,
                            running: true,
                        })
                    }
                    break;
                }
            }
        }

        self.character.update(v_screen, app_ctx, game_ctx);
    }
}
