use crate::app::app_context::AppContext;
use crate::app::common::lazy_bitmap::LazyBitmap;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::common::v_sprite::VSprite;
use crate::app::game::game_context::GameContext;
use alloc::vec::Vec;
use pd::graphics::{BitmapFlip, BitmapFlipExt};

pub struct ManaDrops {
    id_counter: i32,
    drops: Vec<ManaDrop>,
    bitmap: LazyBitmap,
}

impl Default for ManaDrops {
    fn default() -> Self {
        let path = "assets/img/items/bottle.png";
        let bitmap = LazyBitmap::new(path.into());
        Self {
            id_counter: 0,
            drops: Vec::new(),
            bitmap,
        }
    }
}

struct ManaDrop {
    descriptor: ManaDropDescriptor,
    sprite: VSprite,
}

#[derive(Copy, Clone)]
pub struct ManaDropDescriptor {
    id: i32,
    position: Position,
}

impl ManaDropDescriptor {
    pub fn position(&self) -> Position {
        self.position
    }
}

impl ManaDrops {
    pub fn drop(&mut self, position: Position) {
        self.id_counter += 1;
        let drop = ManaDrop {
            descriptor: ManaDropDescriptor {
                id: self.id_counter,
                position,
            },
            sprite: VSprite::new(position),
        };
        self.drops.push(drop);
    }

    pub fn find_nearest(&mut self, from: Position) -> Option<(ManaDropDescriptor, f32)> {
        let mut min_distance = f32::MAX;
        let mut best_drop = None;
        for drop in &self.drops {
            let drop_position = drop.descriptor.position;
            if !drop_position.is_in_reach(from) {
                continue;
            }

            let distance = from.best_distance(drop_position);
            if distance < min_distance {
                min_distance = distance;
                best_drop = Some(drop.descriptor)
            }
        }

        best_drop.map(|d| (d, min_distance))
    }

    pub fn collect(&mut self, drop: ManaDropDescriptor) -> Option<()> {
        let id = drop.id;
        let index = self.drops.iter().position(|c| c.descriptor.id == id)?;
        self.drops.remove(index);
        Some(())
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) {
        for drops in &mut self.drops {
            let (sprite, is_new) = drops.sprite.update(app_ctx.sprites_cache(), v_screen);
            if sprite.is_some() && is_new {
                let sprite = sprite.unwrap();
                sprite.set_image(self.bitmap.get(), BitmapFlip::Unflipped)
            }
        }
    }
}
