use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::common::v_sprite::VSprite;
use crate::app::common::FloatEqEpsilon;
use crate::app::game::common::attack::attack_kind::AttackKind;
use crate::app::game::common::character::character_animations::CharacterAnimationDirection;
use crate::app::game::common::character::character_animator::CharacterAnimator;
use crate::app::game::common::character::character_class::CharacterClass;
use crate::app::game::common::character::character_state::CharacterState;
use crate::app::game::common::character::character_view::character_hp_bar::CharacterHpBar;
use crate::app::game::game_context::GameContext;
use core::ffi::c_float;
use micromath::F32Ext;

mod character_hp_bar;
pub mod character_view_registry;

pub(in crate::app::game) struct CharacterView {
    class: CharacterClass,
    animator: CharacterAnimator,
    sprite: VSprite,
    hp_bar: CharacterHpBar,
}

impl CharacterView {
    pub(in crate::app::game) fn new(class: CharacterClass, start_position: Position) -> Self {
        Self {
            class,
            animator: CharacterAnimator::default(),
            sprite: VSprite::new(start_position),
            hp_bar: CharacterHpBar::new(start_position),
        }
    }

    pub(in crate::app::game) fn update(
        &mut self,
        state: &mut CharacterState,
        new_position: Position,
        attacking: Option<(AttackKind, Position)>,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        let current_position = self.sprite.position();

        if state.is_dying() {
            self.animator.request_death()
        }

        let distance = if !current_position.x().eq_eps(new_position.x())
            || !current_position.y().eq_eps(new_position.y())
        {
            let (direction, distance) = get_deltas(
                current_position.x(),
                current_position.y(),
                new_position.x(),
                new_position.y(),
                v_screen.map_spec(),
            );
            self.animator.update_direction(direction);

            distance
        } else {
            0.0
        };

        self.sprite.move_to(new_position);

        self.animator.update_movement(distance, app_ctx);

        if let Some((kind, victim_position)) = attacking {
            let (direction, _) = get_deltas(
                current_position.x(),
                current_position.y(),
                victim_position.x(),
                victim_position.y(),
                v_screen.map_spec(),
            );
            self.animator.update_direction(direction);

            self.animator.request_attack(kind);
        }

        self.animator.update();

        let (sprite, _) = self.sprite.update(app_ctx.sprites_cache(), v_screen);

        if let Some(sprite) = sprite {
            let animations = game_ctx
                .character_view_registry()
                .animations_registry()
                .get(self.class);
            self.animator.apply_frame(animations, sprite);
        }

        self.hp_bar
            .update(state, current_position, v_screen, app_ctx, game_ctx);
    }
}

fn get_deltas(
    prev_x: c_float,
    prev_y: c_float,
    new_x: c_float,
    new_y: c_float,
    spec: MapSpec,
) -> (CharacterAnimationDirection, c_float) {
    let delta_x = prev_x - new_x;

    let mut delta_y = prev_y - new_y;
    if delta_y.abs() >= spec.end() / 2.0 {
        // it's cross border
        delta_y = spec.end() - prev_y - new_y;
        if prev_y < new_y {
            delta_y *= -1.0;
        }
    }

    let abs_x = delta_x.abs();
    let abs_y = delta_y.abs();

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

    let length = (delta_x * delta_x + delta_y * delta_y).sqrt();

    (direction, length)
}
