use crate::app::app_context::AppContext;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::common::v_sprite::VSprite;
use crate::app::game::core::character::character_state::CharacterState;
use crate::app::game::game_context::GameContext;
use pd::graphics::bitmap::{Bitmap, Color};
use pd::graphics::{BitmapFlip, BitmapFlipExt};

pub(in crate::app::game) struct CharacterHpBar {
    sprite: VSprite,
}

const Y_SHIFT: f32 = 12f32;

const WIDTH: i32 = 32;
const HEIGHT: i32 = 4;

impl CharacterHpBar {
    pub(in crate::app::game) fn bitmap() -> Bitmap {
        Bitmap::new(WIDTH, HEIGHT, Color::BLACK).expect("hp_bar_bitmap")
    }

    pub fn new(character_position: Position) -> Self {
        Self {
            sprite: VSprite::new(Self::align(character_position)),
        }
    }

    pub fn update(
        &mut self,
        state: &mut CharacterState,
        character_position: Position,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        self.sprite.move_to(Self::align(character_position));
        let (sprite, is_new) = self.sprite.update(app_ctx.sprites_cache(), v_screen);
        if let Some(sprite) = sprite {
            if is_new {
                sprite.set_image(
                    game_ctx.character_view_registry().hp_bar_bitmap(),
                    BitmapFlip::Unflipped,
                );
            }

            let max_hp = state.max_hp() as i32;
            let sprite_width = state.hp().min(max_hp) * WIDTH / max_hp;
            sprite.set_size(sprite_width as f32, HEIGHT as f32);
        }
    }

    fn align(character_position: Position) -> Position {
        Position::new(
            character_position.x(),
            character_position.y() + Y_SHIFT,
            *character_position.map_spec(),
        )
    }
}
