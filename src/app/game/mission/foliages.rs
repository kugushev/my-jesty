use crate::app::app_context::AppContext;
use crate::app::common::lazy_bitmap::LazyBitmap;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::position::Position;
use crate::app::common::v_screen::{VScreen, MAP_PADDING, SCREEN_WIDTH};
use crate::app::common::v_sprite::VSprite;
use crate::app::game::game_context::GameContext;
use alloc::vec::Vec;
use alloc::{format, vec};
use pd::graphics::{BitmapFlip, BitmapFlipExt};

pub(super) struct Foliages {
    items: Vec<Foliage>,
    bitmaps: FoliageBitmapsRegistry,
}

const ANTI_DENSITY: i32 = 100;

impl Foliages {
    pub(super) fn new(
        map_spec: MapSpec,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) -> Self {
        let mut items = vec![];
        for _ in 0..(map_spec.height() / ANTI_DENSITY) {
            let x = app_ctx
                .random()
                .next_range(MAP_PADDING, SCREEN_WIDTH as i32 - MAP_PADDING);
            let y = app_ctx.random().next_range(0, map_spec.height());
            let p = Position::new(x as f32, y as f32, map_spec);

            items.push(Foliage {
                sprite: VSprite::new(p),
            })
        }

        Self {
            items,
            bitmaps: FoliageBitmapsRegistry::default(),
        }
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) {
        let mut i = 0;
        for item in &mut self.items {
            let (sprite, is_new) = item.sprite.update(app_ctx.sprites_cache(), v_screen);
            if let Some(sprite) = sprite {
                if is_new {
                    let idx = i % self.bitmaps.items.len();
                    let bitmap = self.bitmaps.items[idx].get();
                    sprite.set_image(bitmap, BitmapFlip::Unflipped);
                }
            }
            i += 1;
        }
    }
}

struct Foliage {
    sprite: VSprite,
}

struct FoliageBitmapsRegistry {
    items: Vec<LazyBitmap>,
}
impl Default for FoliageBitmapsRegistry {
    fn default() -> Self {
        let mut vec = vec![];

        for i in 1..6 {
            let path = format!("assets/img/items/foliage{}.png", i);
            vec.push(LazyBitmap::new(path))
        }

        Self { items: vec }
    }
}
