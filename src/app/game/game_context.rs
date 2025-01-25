use crate::app::game::character::character_animations_registry::CharacterAnimationsRegistry;
use alloc::vec::Vec;
use core::ffi::c_float;
use pd::graphics::{BitmapDrawMode, BitmapDrawModeExt};
use pd::sprite::Sprite;

#[derive(Default)]
pub struct GameContext {
    character_animations_registry: CharacterAnimationsRegistry,
    sprites_cache: Vec<Sprite>,
}

impl GameContext {
    pub fn character_animations_registry(&mut self) -> &mut CharacterAnimationsRegistry {
        &mut self.character_animations_registry
    }

    pub fn get_sprite(&mut self, x: c_float, y: c_float) -> Sprite {
        let sprite = self.sprites_cache.pop().unwrap_or_else(|| {
            let sprite = Sprite::new();
            sprite.set_draw_mode(BitmapDrawMode::Copy);
            sprite.add();
            sprite
        });
        sprite.move_to(x, y);
        sprite
    }

    pub fn return_sprite(&mut self, sprite: Sprite) {
        sprite.move_to(-100.0, 0.0);
        self.sprites_cache.push(sprite);
    }
}
