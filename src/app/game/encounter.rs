mod position;
mod region;

use crate::app::app_context::AppContext;
use crate::app::game::encounter::region::Region;
use crate::app::game::game_context::GameContext;
use alloc::vec;
use alloc::vec::Vec;
use core::ffi::c_int;
use pd::graphics::bitmap::table::BitmapTable;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::{
    bitmap, BitmapDrawMode, BitmapDrawModeExt, BitmapFlip, BitmapFlipExt, Graphics,
};
use pd::sprite::{update_and_draw_sprites, Sprite};

pub struct Encounter {
    region: Region,
    spritesheet: BitmapTable<bitmap::api::Cache>,
    frame: c_int,
    sprites: Vec<Sprite>,
}

impl Encounter {
    pub(super) fn new(app_ctx: &mut AppContext) -> Self {
        let region = Region::new(app_ctx);

        let spritesheet = BitmapTable::<bitmap::api::Cache>::load(
            // "assets/img/chars/spritesheets/mal_orc/Weapon Idle Down Sheet001.png",
            "assets/img/chars/spritesheets/mal_orc/swing",
        )
        .expect("Missing mal_orc.png");

        let bitmap = spritesheet
            .get::<bitmap::api::Cache>(0)
            .expect("Missing item in spritesheet");

        let mut sprites = vec![];
        for poi in region.items() {
            let sprite = Sprite::new();
            sprite.set_draw_mode(BitmapDrawMode::Copy);
            sprite.set_image(&bitmap, BitmapFlip::Unflipped);
            sprite.move_to(poi.x as _, poi.y as _);
            sprite.add();

            sprites.push(sprite);
        }

        Self {
            region,
            sprites,
            spritesheet,
            frame: 0,
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        self.frame += 1;
        
        if self.frame >= 60 { 
            self.frame = 0;
        }

        let bitmap = self.spritesheet
            .get::<bitmap::api::Cache>(self.frame)
            .expect("Missing item in spritesheet");

        for sprite in self.sprites.iter_mut() {
            sprite.set_image(&bitmap, BitmapFlip::Unflipped);
        }

        update_and_draw_sprites();
    }
}
