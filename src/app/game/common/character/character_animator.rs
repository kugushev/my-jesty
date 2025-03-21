use crate::app::app_context::AppContext;
use crate::app::game::common::attack::attack_kind::AttackKind;
use crate::app::game::common::character::character_animations::{
    CharacterAnimationDirection, CharacterAnimationKind, CharacterAnimationsSpritesheets,
};
use crate::app::game::common::character::CHARACTER_SPEED;
use crate::app::APP_FPS;
use core::ffi::{c_float, c_int};
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt};
use pd::sprite::Sprite;
use AttackKind::{Spell, Stab, Swing};
use CharacterAnimationDirection::{Down, Left, Right, Up};
use CharacterAnimationKind::{Attack, Die, Hurt, Idle, Run, Walk};

pub(in crate::app::game) struct CharacterAnimator {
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
    pub(in crate::app::game) fn update(&mut self) {
        self.frame_counter += 1;
        if self.frame_counter >= APP_FPS {
            if matches!(self.current_kind, Die) {
                self.frame_counter = APP_FPS - 1;
                return;
            }

            self.frame_counter = 0;

            if self.current_kind.is_one_shot() {
                self.current_kind = Idle;
            }
        }
    }

    pub(in crate::app::game) fn update_direction(&mut self, direction: CharacterAnimationDirection) {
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

    pub(in crate::app::game) fn update_movement(&mut self, distance: c_float, app_ctx: &mut AppContext) {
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

    pub(crate) fn request_death(&mut self) {
        self.change_kind(Die);
    }

    pub(crate) fn request_attack(&mut self, kind: AttackKind) {
        self.change_kind(Attack(kind));
    }

    pub(in crate::app::game) fn apply_frame(
        &mut self,
        animations: &CharacterAnimationsSpritesheets,
        sprite: &mut Sprite,
    ) {
        let spritesheet = match (self.current_kind, self.current_direction) {
            (Attack(Stab), Down) => animations.stab_down.as_ref(),
            (Attack(Stab), Up) => animations.stab_up.as_ref(),
            (Attack(Stab), Left) => animations.stab_side.as_ref(),
            (Attack(Stab), Right) => animations.stab_side.as_ref(),
            (Attack(Swing), Down) => animations.swing_down.as_ref(),
            (Attack(Swing), Up) => animations.swing_up.as_ref(),
            (Attack(Swing), Left) => animations.swing_side.as_ref(),
            (Attack(Swing), Right) => animations.swing_side.as_ref(),
            (Attack(Spell), Down) => animations.spell_down.as_ref(),
            (Attack(Spell), Up) => animations.spell_up.as_ref(),
            (Attack(Spell), Left) => animations.spell_side.as_ref(),
            (Attack(Spell), Right) => animations.spell_side.as_ref(),
            (Idle, Down) => Some(&animations.idle_down),
            (Idle, Up) => Some(&animations.idle_up),
            (Idle, Left) => Some(&animations.idle_side),
            (Idle, Right) => Some(&animations.idle_side),
            (Walk, Down) => Some(&animations.walk_down),
            (Walk, Up) => Some(&animations.walk_up),
            (Walk, Left) => Some(&animations.walk_side),
            (Walk, Right) => Some(&animations.walk_side),
            (Run, Down) => Some(&animations.run_down),
            (Run, Up) => Some(&animations.run_up),
            (Run, Left) => Some(&animations.run_side),
            (Run, Right) => Some(&animations.run_side),
            (Hurt, Down) => Some(&animations.hurt_down),
            (Hurt, Up) => Some(&animations.hurt_up),
            (Hurt, Left) => Some(&animations.hurt_side),
            (Hurt, Right) => Some(&animations.hurt_side),
            (Die, Down) => Some(&animations.die_down),
            (Die, Up) => Some(&animations.die_up),
            (Die, Left) => Some(&animations.die_side),
            (Die, Right) => Some(&animations.die_side),
        };

        if spritesheet.is_none() {
            println!(
                "Missing spritesheet {:?}, {:?}",
                self.current_kind, self.current_direction
            );
            return;
        }

        let bitmap = spritesheet
            .unwrap()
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
        if kind == Idle && self.current_kind.is_one_shot() {
            return;
        }

        if self.current_kind != kind {
            self.current_kind = kind;
            self.frame_counter = 0;
        }
    }
}
