use crate::app::app_context::AppContext;
use crate::app::common::{FloatEqEpsilon, Position};
use crate::app::game::character::character_animations::CharacterAnimationDirection;
use crate::app::game::character::character_animator::CharacterAnimator;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::game_context::GameContext;
use core::ffi::c_float;
use libm::{fabsf, sqrtf};
use pd::graphics::{BitmapDrawMode, BitmapDrawModeExt};
use pd::sprite::Sprite;

pub(super) struct CharacterView {
    class: CharacterClass,
    animator: CharacterAnimator,
    sprite: Sprite,
}

impl Drop for CharacterView {
    fn drop(&mut self) {
        self.sprite.remove();
    }
}

impl CharacterView {
    pub(super) fn new(class: CharacterClass, start_position: Position) -> Self {
        let animator = CharacterAnimator::default();

        let sprite = Sprite::new();
        sprite.set_draw_mode(BitmapDrawMode::Copy);
        sprite.move_to(start_position.x, start_position.y);
        sprite.add();

        Self {
            class,
            animator,
            sprite,
        }
    }

    pub(super) fn update(
        &mut self,
        new_position: Position,
        attack: bool,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        let (sprite_x, sprite_y) = self.sprite.position();

        let distance = if !sprite_x.eq_eps(new_position.x) || !sprite_y.eq_eps(new_position.y) {
            let (direction, distance) =
                get_deltas(sprite_x, sprite_y, new_position.x, new_position.y);
            self.animator.update_direction(direction);

            self.sprite.move_to(new_position.x, new_position.y);
            distance
        } else {
            0.0
        };

        self.animator.update_movement(distance, app_ctx);

        if attack {
            self.animator.request_attack();
        }

        self.animator.update();

        let animations = game_ctx.character_animations_registry().get(self.class);
        self.animator
            .apply_frame(animations, &mut self.sprite);
    }
}

fn get_deltas(
    prev_x: c_float,
    prev_y: c_float,
    new_x: c_float,
    new_y: c_float,
) -> (CharacterAnimationDirection, c_float) {
    let delta_x = prev_x - new_x;
    let delta_y = prev_y - new_y;

    let abs_x = fabsf(delta_x);
    let abs_y = fabsf(delta_y);

    let direction = if abs_x > abs_y {
        if delta_x < 0.0 {
            CharacterAnimationDirection::Right
        } else {
            CharacterAnimationDirection::Left
        }
    } else {
        if delta_y > 0.0 {
            CharacterAnimationDirection::Up
        } else {
            CharacterAnimationDirection::Down
        }
    };

    let length = sqrtf(delta_x * delta_x + delta_y * delta_y);

    (direction, length)
}
