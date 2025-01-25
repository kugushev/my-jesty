use crate::app::app_context::AppContext;
use crate::app::common::Position;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::character::character_view::CharacterView;
use crate::app::game::game_context::GameContext;
use core::ffi::c_float;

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
            view: CharacterView::new(class),
        }
    }

    pub fn update(
        &mut self,
        view_offset: c_float,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        // random walk

        let mut x = 0f32;
        let mut y = 0f32;

        let tracker = app_ctx.buttons_tracker();

        let attack = if tracker.b().pressed_this_frame() {
            true
        } else {
            let delta = app_ctx.delta_time()
                * if tracker.a().pressed() {
                    CHARACTER_SPEED * 2.0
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
            false
        };

        self.position.x += x;
        self.position.y += y;

        self.view.update(self.position, view_offset, attack, app_ctx, game_ctx)
    }
}
