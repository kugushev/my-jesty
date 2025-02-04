use crate::app::app_context::AppContext;
use crate::app::game::character::character_animations::{
    CharacterAnimationDirection, CharacterAnimationKind, CharacterAnimationsSpritesheets,
};
use crate::app::game::character::CHARACTER_SPEED;
use crate::app::APP_FPS;
use core::ffi::{c_float, c_int};
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt};
use pd::sprite::Sprite;
use CharacterAnimationDirection::{Down, Left, Right, Up};
use CharacterAnimationKind::{Attack, Die, Hurt, Idle, Run, Walk};

pub(super) struct CharacterAnimator {
    frame_counter: c_int,
    current_kind: CharacterAnimationKind,
    current_direction: CharacterAnimationDirection,
    last_frame_direction_change_requested: bool,
}

impl Default for CharacterAnimator {
    fn default() -> Self {
        Self {
            frame_counter: 0,
            current_kind: Idle,
            current_direction: Down,
            last_frame_direction_change_requested: false,
        }
    }
}

impl CharacterAnimator {
    pub(super) fn update(&mut self) {
        self.frame_counter += 1;
        if self.frame_counter >= APP_FPS {
            self.frame_counter = 0;

            if self.current_kind == Attack {
                self.current_kind = Idle;
            }
        }
    }

    pub(super) fn update_direction(&mut self, direction: CharacterAnimationDirection) {
        if self.current_direction != direction {
            // anti shake
            if self.last_frame_direction_change_requested {
                self.current_direction = direction;
                self.frame_counter = 0;
                self.last_frame_direction_change_requested = false;
            } else {
                self.last_frame_direction_change_requested = true;
            }
        } else {
            self.last_frame_direction_change_requested = false;
        }
    }

    pub(super) fn update_movement(&mut self, distance: c_float, app_ctx: &mut AppContext) {
        let walk_distance = 0.0;
        let run_distance = app_ctx.delta_time() * CHARACTER_SPEED * 1.5;
        let kind = if distance > run_distance {
            Run
        } else if distance > walk_distance {
            Walk
        } else {
            Idle
        };
        self.change_kind(kind);
    }

    pub(crate) fn request_attack(&mut self) {
        self.change_kind(Attack);
    }

    pub(super) fn apply_frame(
        &mut self,
        animations: &CharacterAnimationsSpritesheets,
        sprite: &mut Sprite,
    ) {
        let spritesheet = match (self.current_kind, self.current_direction) {
            (Attack, Down) => &animations.attack_down,
            (Attack, Up) => &animations.attack_up,
            (Attack, Left) => &animations.attack_side,
            (Attack, Right) => &animations.attack_side,
            (Idle, Down) => &animations.idle_down,
            (Idle, Up) => &animations.idle_up,
            (Idle, Left) => &animations.idle_side,
            (Idle, Right) => &animations.idle_side,
            (Walk, Down) => &animations.walk_down,
            (Walk, Up) => &animations.walk_up,
            (Walk, Left) => &animations.walk_side,
            (Walk, Right) => &animations.walk_side,
            (Run, Down) => &animations.run_down,
            (Run, Up) => &animations.run_up,
            (Run, Left) => &animations.run_side,
            (Run, Right) => &animations.run_side,
            (Hurt, Down) => &animations.hurt_down,
            (Hurt, Up) => &animations.hurt_up,
            (Hurt, Left) => &animations.hurt_side,
            (Hurt, Right) => &animations.hurt_side,
            (Die, Down) => &animations.die_down,
            (Die, Up) => &animations.die_up,
            (Die, Left) => &animations.die_side,
            (Die, Right) => &animations.die_side,
        };

        let bitmap = spritesheet
            .get::<bitmap::api::Cache>(self.frame_counter)
            .expect("Missing frame in spritesheet");

        let flip = if self.current_direction == Left {
            BitmapFlip::FlippedX
        } else {
            BitmapFlip::Unflipped
        };

        sprite.set_image(&bitmap, flip);
    }

    fn change_kind(&mut self, kind: CharacterAnimationKind) {
        // don't interrupt one-shot with Idle
        if kind == Idle && self.current_kind == Attack {
            return;
        }

        if self.current_kind != kind {
            self.current_kind = kind;
            self.frame_counter = 0;
        }
    }
}
