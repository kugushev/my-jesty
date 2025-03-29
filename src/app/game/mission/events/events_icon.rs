use crate::app::app_context::AppContext;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::common::v_sprite::VSprite;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt};

pub struct EventIcon {
    position: Position,
    question_sprite: VSprite,
    dot_sprite: VSprite,
    animate_down: bool,
    animation: f32,
}

impl EventIcon {
    pub(super) fn new(position: Position) -> Self {
        Self {
            position,
            question_sprite: VSprite::new(position),
            dot_sprite: VSprite::new(position),
            animate_down: false,
            animation: 0.0,
        }
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub(super) fn update(
        &mut self,
        question: &Bitmap<bitmap::api::Cache>,
        dot: &Bitmap<bitmap::api::Cache>,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
    ) {
        const ANIMATION_DISTANCE: f32 = -4.0;
        const SPEED: f32 = 8.0;
        if self.animate_down {
            self.animation += app_ctx.delta_time() * SPEED;
            if self.animation > 0.0 {
                self.animate_down = false;
            }
        } else {
            self.animation -= app_ctx.delta_time() * SPEED;
            if self.animation < ANIMATION_DISTANCE {
                self.animate_down = true;
            }
        }

        let mut position = self.position;
        position.change(position.x(), position.y() + self.animation);
        self.question_sprite.move_to(position);

        let (sprite, is_new) = self.dot_sprite.update(app_ctx.sprites_cache(), v_screen);
        if let Some(sprite) = sprite {
            if is_new {
                sprite.set_image(dot, BitmapFlip::Unflipped);
            }
        }

        let (sprite, is_new) = self
            .question_sprite
            .update(app_ctx.sprites_cache(), v_screen);
        if let Some(sprite) = sprite {
            if is_new {
                sprite.set_image(question, BitmapFlip::Unflipped);
            }
        }
    }
}
