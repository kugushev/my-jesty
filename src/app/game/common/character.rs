use crate::app::app_context::AppContext;
use crate::app::common::math_ex::VectorEx;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::common::attack::attack_kind::AttackKind;
use crate::app::game::common::character::character_class::CharacterClass;
use crate::app::game::common::character::character_state::CharacterState;
use crate::app::game::common::character::character_stats::{CharacterStats, CharacterStatsSnapshot};
use crate::app::game::common::character::character_task::CharacterTask;
use crate::app::game::common::character::character_view::CharacterView;
use crate::app::game::game_context::GameContext;
use alloc::rc::Rc;
use core::cell::RefCell;
use core::ops::Mul;
use micromath::vector::Vector;

pub mod character_aggregator;
mod character_animations;
pub mod character_animations_registry;
mod character_animator;
mod character_attributes;
pub mod character_class;
pub mod character_state;
pub mod character_stats;
pub mod character_task;
pub mod character_view;

const CHARACTER_SPEED: f32 = 20.0;
const ATTACK_COOLDOWN: f32 = 1.0;
pub const MELEE_DISTANCE: f32 = 32.0;

pub struct Character {
    class: CharacterClass,
    stats: Rc<RefCell<CharacterStats>>,
    state: CharacterState,
    position: Position,
    view: CharacterView,
    current_task: CharacterTask,
}

impl Character {
    pub fn new(class: CharacterClass, start_position: Position, stats: CharacterStats) -> Self {
        let stats = Rc::new(RefCell::new(stats));
        let state = CharacterState::new(class, stats.clone());
        Self {
            class,
            stats,
            state,
            position: start_position,
            view: CharacterView::new(class, start_position),
            current_task: CharacterTask::None,
        }
    }

    pub fn stats_snapshot(&self) -> CharacterStatsSnapshot {
        self.stats.borrow().snapshot()
    }

    pub fn stats(&self) -> Rc<RefCell<CharacterStats>> {
        self.stats.clone()
    }

    pub fn state(&self) -> &CharacterState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut CharacterState {
        &mut self.state
    }

    pub fn class(&self) -> CharacterClass {
        self.class
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn task(&self) -> &CharacterTask {
        &self.current_task
    }

    pub fn set_task(&mut self, task: CharacterTask) {
        self.current_task = task;
    }

    pub fn update(
        &mut self,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        let mut attacking = None;
        if !self.state.is_dying() {
            self.handle_tasks(app_ctx, &mut attacking);
        }

        self.state.update(app_ctx, game_ctx);

        self.view.update(
            &mut self.state,
            self.position,
            attacking,
            v_screen,
            app_ctx,
            game_ctx,
        )
    }

    fn handle_tasks(
        &mut self,
        app_ctx: &mut AppContext,
        attacking: &mut Option<(AttackKind, Position)>,
    ) {
        match &mut self.current_task {
            CharacterTask::None => {}
            CharacterTask::MoveTo { target, running } => {
                let delta = app_ctx.delta_time()
                    * if *running {
                        CHARACTER_SPEED * 3.0
                    } else {
                        CHARACTER_SPEED
                    };

                let current = self.position.vec();
                let direction = self.position.best_direction(*target);
                let magnitude = direction.magnitude();
                let steering = if magnitude > delta {
                    direction.normalized().mul(delta)
                } else {
                    self.complete_task();
                    direction
                };
                let new_position = current + steering;

                self.position.change(new_position.x, new_position.y);
            }
            CharacterTask::Attack {
                target,
                cooldown,
                kind,
            } => {
                if let Some(current_cooldown) = cooldown {
                    *current_cooldown = *current_cooldown - app_ctx.delta_time();
                    if *current_cooldown <= 0.0 {
                        self.complete_task();
                    }
                } else {
                    *attacking = Some((*kind, *target));
                    *cooldown = Some(ATTACK_COOLDOWN)
                }
            }
        }
    }

    fn complete_task(&mut self) {
        self.current_task = CharacterTask::None;
    }
}
