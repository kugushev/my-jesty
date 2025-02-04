use crate::app::app_context::AppContext;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::character::character_view::CharacterView;
use crate::app::game::game_context::GameContext;

mod character_animations;
pub mod character_animations_registry;
mod character_animator;
pub mod character_class;
mod character_view;

const CHARACTER_SPEED: f32 = 20.0;
pub struct Character {
    class: CharacterClass,
    position: Position,
    view: CharacterView,
}

impl Character {
    pub fn new(class: CharacterClass, start_position: Position) -> Self {
        Self {
            class,
            position: start_position,
            view: CharacterView::new(class, start_position),
        }
    }

    pub fn update(
        &mut self,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        // todo: random walk

        let mut x = 0f32;
        let mut y = 0f32;

        let tracker = app_ctx.buttons_tracker();

        let attacking = if tracker.b().pressed_this_frame() {
            let attacks = self.class.attacks();
            let rand_idx = app_ctx.random().next_range(0, attacks.len() as i32);
            Some(attacks[rand_idx as usize])
        } else {
            let delta = app_ctx.delta_time()
                * if tracker.a().pressed() {
                    CHARACTER_SPEED * 3.0
                } else {
                    CHARACTER_SPEED
                };

            if tracker.left().pressed() {
                x -= delta;
            } else if tracker.right().pressed() {
                x += delta;
            }
            if tracker.up().pressed() {
                y -= delta;
            } else if tracker.down().pressed() {
                y += delta;
            }
            None
        };

        self.position
            .change(self.position.x() + x, y + self.position.y());

        self.view
            .update(self.position, attacking, v_screen, app_ctx, game_ctx)
    }
}
