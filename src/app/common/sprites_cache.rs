use alloc::vec::Vec;
use pd::graphics::{BitmapDrawMode, BitmapDrawModeExt};
use pd::sprite::Sprite;

#[derive(Default)]
pub struct SpritesCache {
    cache: Vec<Sprite>,
}

impl Drop for SpritesCache {
    fn drop(&mut self) {
        for sprite in &self.cache {
            sprite.remove();
        }
        self.cache.clear();
    }
}

impl SpritesCache {
    pub(super) fn get_sprite(&mut self) -> Sprite {
        let sprite = self.cache.pop().unwrap_or_else(|| {
            let sprite = Sprite::new();
            sprite.set_draw_mode(BitmapDrawMode::Copy);
            sprite.add();
            sprite
        });
        sprite
    }

    pub(super) fn return_sprite(&mut self, sprite: Sprite) {
        sprite.move_to(-100.0, 0.0);
        sprite.set_draw_mode(BitmapDrawMode::Copy);
        self.cache.push(sprite);
    }
}
