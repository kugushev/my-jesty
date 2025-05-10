use crate::app::app_context::AppContext;
use crate::app::common::lazy_bitmap::LazyBitmap;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::position::Position;
use crate::app::common::v_screen::{VScreen, SCREEN_WIDTH};
use crate::app::common::v_sprite::VSprite;
use crate::app::game::game_context::GameContext;
use alloc::vec::Vec;
use alloc::{format, vec};
use pd::graphics::bitmap::table::BitmapTable;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt};

pub(super) struct Foliages {
    items: Vec<Foliage>,
    indices: Vec<i32>,
    dungeon_indices: Vec<i32>,
    bitmaps: FoliageBitmapsRegistry,
    bitmap_table: BitmapTable<bitmap::api::Cache>,
    side_table: BitmapTable<bitmap::api::Cache>,
    dungeon_table: BitmapTable<bitmap::api::Cache>,
}

const ANTI_DENSITY: i32 = 10;

impl Foliages {
    pub(super) fn new(map_spec: MapSpec, app_ctx: &mut AppContext) -> Self {
        let mut items = vec![];
        // for _ in 0..(map_spec.height() / ANTI_DENSITY) {
        //     let position = map_spec.get_random_position(app_ctx.random());
        //     items.push(Foliage {
        //         sprite: VSprite::new(position),
        //     })
        // }

        const HEIGHT: i32 = 64;
        const ALIGN: f32 = 32.0;
        for i in 0..map_spec.height() / HEIGHT {
            let y = i * HEIGHT;
            let position = Position::new(SCREEN_WIDTH - ALIGN, y as f32 + ALIGN, map_spec);
            items.push(Foliage {
                is_dungeon: i % 6 < 3,
                sprite: VSprite::new(position),
            })
        }
        items.push(Foliage {
            is_dungeon: false,
            sprite: VSprite::new(Position::new(
                SCREEN_WIDTH - ALIGN,
                map_spec.end() - ALIGN,
                map_spec,
            )),
        });

        let bitmap_table =
            BitmapTable::load("assets/img/items/ExtraObjects").expect("ExtraObjects not found");

        let side_table =
            BitmapTable::load("assets/img/items/Grassland").expect("Grassland not found");
        let dungeon_table =
            BitmapTable::load("assets/img/items/Dungeon").expect("Dungeon not found");
        Self {
            items,
            bitmaps: FoliageBitmapsRegistry::default(),
            bitmap_table,
            side_table,
            dungeon_table,
            dungeon_indices: vec![53, 69, 85],
            indices: vec![
                96, 112,
                128,
                // 4, 20, 36, 37, 49, 57, 58, 60, 61, 62, 63, 73, 96, 97, 130, 131, 132, 134, 138,
                // 169, 175, 183, 188, 199, 200, 201, 204, 220, 237, 251,
            ],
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
                    if item.is_dungeon {
                        let idx = self.dungeon_indices[i % self.dungeon_indices.len()];
                        if let Some(bitmap) = self.dungeon_table.get::<bitmap::api::Cache>(idx) {
                            sprite.set_image(bitmap, BitmapFlip::Unflipped);
                        } else {
                            println!("Error, bitmap not found for foliage");
                        }
                    } else {
                        let idx = self.indices[i % self.indices.len()];
                        if let Some(bitmap) = self.side_table.get::<bitmap::api::Cache>(idx) {
                            sprite.set_image(bitmap, BitmapFlip::Unflipped);
                        } else {
                            println!("Error, bitmap not found for foliage");
                        }
                    }

                    // let idx = i % self.bitmaps.items.len();
                    // let bitmap = self.bitmaps.items[idx].get();
                    // sprite.set_image(bitmap, BitmapFlip::Unflipped);
                }
            }
            i += 1;
        }
    }
}

struct Foliage {
    is_dungeon: bool,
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
