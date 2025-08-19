use crate::app::app_context::AppContext;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::common::v_sprite::VSprite;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt};

pub struct EventIcon {
    position: Position,
    active_sprite: VSprite,
    passive_sprite: VSprite,
    animate_down: bool,
    animation: f32,
}

impl EventIcon {
    pub fn new(position: Position) -> Self {
        let mut top_sprite = VSprite::new(position);
        top_sprite.set_explicit_z(Some(i16::MAX));
        let mut dot_sprite = VSprite::new(position);
        dot_sprite.set_explicit_z(Some(i16::MAX));
        Self {
            position,
            active_sprite: top_sprite,
            passive_sprite: dot_sprite,
            animate_down: false,
            animation: 0.0,
        }
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn update(
        &mut self,
        active: &Bitmap<bitmap::api::Cache>,
        passive: Option<&Bitmap<bitmap::api::Cache>>,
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
        self.active_sprite.move_to(position);

        let (sprite, is_new) = self
            .passive_sprite
            .update(app_ctx.sprites_cache(), v_screen);
        if let Some(sprite) = sprite {
            if let Some(dot) = passive {
                if is_new {
                    sprite.set_image(dot, BitmapFlip::Unflipped);
                }
            }
        }

        let (sprite, is_new) = self.active_sprite.update(app_ctx.sprites_cache(), v_screen);
        if let Some(sprite) = sprite {
            if is_new {
                sprite.set_image(active, BitmapFlip::Unflipped);
            }
        }
    }
}
