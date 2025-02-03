use crate::app::app_context::AppContext;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::common::v_sprite::VSprite;
use crate::app::common::FloatEqEpsilon;
use crate::app::game::character::character_animations::CharacterAnimationDirection;
use crate::app::game::character::character_animator::CharacterAnimator;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::game_context::GameContext;
use core::ffi::c_float;
use libm::{fabsf, sqrtf};

pub(super) struct CharacterView {
    class: CharacterClass,
    animator: CharacterAnimator,
    sprite: VSprite,
}

impl CharacterView {
    pub(super) fn new(class: CharacterClass, start_position: Position) -> Self {
        Self {
            class,
            animator: CharacterAnimator::default(),
            sprite: VSprite::new(start_position),
        }
    }

    pub(super) fn update(
        &mut self,
        new_position: Position,
        is_attacking: bool,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        // const SCREEN_HEIGHT_PLUS_PADDING: f32 = 300.0;
        // if new_position.y > -view_offset + SCREEN_HEIGHT_PLUS_PADDING
        //     || new_position.y < -view_offset
        // {
        //     if let Some(sprite) = self.sprite.take() {
        //         game_ctx.return_sprite(sprite);
        //     }
        //     return;
        // }
        // let sprite = if let Some(sprite) = &mut self.sprite {
        //     sprite
        // } else {
        //     let sprite = game_ctx.get_sprite(new_position.x, new_position.y);
        //     self.sprite = Some(sprite);
        //     self.sprite.as_mut().unwrap()
        // };

        let current_position = self.sprite.position();

        let distance = if !current_position.x().eq_eps(new_position.x())
            || !current_position.y().eq_eps(new_position.y())
        {
            let (direction, distance) = get_deltas(
                current_position.x(),
                current_position.y(),
                new_position.x(),
                new_position.y(),
            );
            self.animator.update_direction(direction);

            distance
        } else {
            0.0
        };

        self.sprite.move_to(new_position);

        self.animator.update_movement(distance, app_ctx);

        if is_attacking {
            self.animator.request_attack();
        }

        self.animator.update();

        let sprite = self.sprite.update(app_ctx.sprites_cache(), v_screen);

        if let Some(sprite) = sprite {
            let animations = game_ctx.character_animations_registry().get(self.class);
            self.animator.apply_frame(animations, sprite);
        }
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
