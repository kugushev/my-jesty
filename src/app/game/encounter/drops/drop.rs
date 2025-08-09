use crate::app::app_context::AppContext;
use crate::app::common::lazy_bitmap::LazyBitmap;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::common::v_sprite::VSprite;
use crate::app::game::encounter::drops::drop_kind::DropKind;
use pd::graphics::{BitmapFlip, BitmapFlipExt};

pub struct Drop {
    pub id: i32,
    pub kind: DropKind,
    pub position: Position,
    pub sprite: VSprite,
}

impl Drop {
    pub fn update(
        &mut self,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        bmp_mana: &mut LazyBitmap,
        bmp_power: &mut LazyBitmap,
        bmp_spell: &mut LazyBitmap,
    ) {
        let (sprite, is_new) = self.sprite.update(app_ctx.sprites_cache(), v_screen);
        if sprite.is_some() && is_new {
            let sprite = sprite.unwrap();
            let bmp = match self.kind {
                DropKind::Mana => bmp_mana.get(),
                DropKind::Power => bmp_power.get(),
                DropKind::Spell => bmp_spell.get(),
            };
            sprite.set_image(bmp, BitmapFlip::Unflipped)
        }
    }
}
