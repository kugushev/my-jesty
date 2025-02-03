use crate::app::common::position::Position;
use crate::app::common::sprites_cache::SpritesCache;
use crate::app::common::v_screen::VScreen;
use crate::app::common::FloatEqEpsilon;
use pd::sprite::Sprite;

pub struct VSprite {
    position: Position,
    sprite: Option<Sprite>,
}

impl Drop for VSprite {
    fn drop(&mut self) {
        if let Some(sprite) = self.sprite.take() {
            sprite.remove()
        }
    }
}

impl VSprite {
    pub fn new(position: Position) -> Self {
        Self {
            position,
            sprite: None,
        }
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn move_to(&mut self, position: Position) {
        self.position = position;
    }

    pub fn update(&mut self, cache: &mut SpritesCache, screen: &VScreen) -> Option<&mut Sprite> {
        let s_x = self.position.x();
        let s_y = screen.map_y(self.position.y());

        match (&mut self.sprite, s_y) {
            (None, None) => {}
            (Some(_), None) => {
                cache.return_sprite(self.sprite.take().unwrap());
            }
            (None, Some(s_y)) => {
                let sprite = cache.get_sprite();
                sprite.move_to(s_x, s_y);
                self.sprite = Some(sprite);
            }
            (Some(sprite), Some(s_y)) => {
                let (sprite_x, sprite_y) = sprite.position();
                if !sprite_x.eq_eps(s_x) || !sprite_y.eq_eps(s_y) {
                    sprite.move_to(s_x, s_y);
                }
            }
        }
        self.sprite.as_mut()
    }

    // pub fn set_image(&mut self, bitmap: &Bitmap<bitmap::api::Cache>) {
    //     self.sprite.set_image(&bitmap, flip);
    // }
}
