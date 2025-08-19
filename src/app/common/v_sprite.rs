use crate::app::common::position::Position;
use crate::app::common::sprites_cache::SpritesCache;
use crate::app::common::v_screen::VScreen;
use crate::app::common::FloatEqEpsilon;
use core::ffi::c_float;
use pd::sprite::Sprite;

pub struct VSprite {
    position: Position,
    sprite: Option<Sprite>,
    explicit_z: Option<i16>,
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
            explicit_z: None,
        }
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn move_to(&mut self, position: Position) {
        self.position = position;
    }

    pub fn set_explicit_z(&mut self, z: Option<i16>) {
        self.explicit_z = z;
    }

    pub fn update(
        &mut self,
        cache: &mut SpritesCache,
        screen: &VScreen,
    ) -> (Option<&mut Sprite>, bool) {
        let s_x = self.position.x();
        let s_y = screen.map_y_to_screen(self.position.y());

        let is_new = match (&mut self.sprite, s_y) {
            (None, None) => false,
            (Some(_), None) => {
                cache.return_sprite(self.sprite.take().unwrap());
                false
            }
            (None, Some(s_y)) => {
                let sprite = cache.get_sprite();
                sprite.move_to(s_x, s_y);
                set_z(s_y, self.explicit_z, &sprite);
                self.sprite = Some(sprite);
                true
            }
            (Some(sprite), Some(s_y)) => {
                let (sprite_x, sprite_y) = sprite.position();
                if !sprite_x.eq_eps(s_x) || !sprite_y.eq_eps(s_y) {
                    sprite.move_to(s_x, s_y);
                    set_z(s_y, self.explicit_z, &sprite);
                }
                false
            }
        };
        (self.sprite.as_mut(), is_new)
    }
}

fn set_z(s_y: c_float, explicit_z: Option<i16>, sprite: &Sprite) {
    let z_index = explicit_z.unwrap_or(s_y as i16);
    sprite.set_z_index(z_index)
}
