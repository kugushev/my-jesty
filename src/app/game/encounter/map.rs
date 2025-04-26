pub mod mana_drops;
pub mod zone;

use crate::app::app_context::AppContext;
use crate::app::campaign::location_kind::LocationKind;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::{VScreen, SCREEN_WIDTH_I32};
use crate::app::game::encounter::cursor::PlayerCursor;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::foliages::Foliages;
use crate::app::game::encounter::map::mana_drops::ManaDrops;
use crate::app::game::encounter::map::zone::Zone;
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::rc::Rc;
use alloc::vec::Vec;
use alloc::{format, vec};
use pd::graphics::bitmap::Bitmap;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt};

pub struct Map {
    map_spec: MapSpec,
    heroes_zone: Zone,
    enemies_zones: Vec<Zone>,
    foliages: Foliages,
    mana_drops: ManaDrops,
    header_bitmap: Rc<Bitmap<bitmap::api::Cache>>,
}

impl Map {
    pub fn new(enc_ctx: &EncounterContext, map_spec: MapSpec, app_ctx: &mut AppContext) -> Self {
        let mut enemies_zones = vec![];
        let mut heroes_zone = None;
        let mut i = 0;
        for location in enc_ctx.locations().items().iter() {
            match location.kind() {
                LocationKind::Home => {
                    if heroes_zone.is_some() {
                        println!("Multiple home locations found");
                    } else {
                        heroes_zone = Some(Zone::new(map_spec, i))
                    }
                }
                LocationKind::Hostile => {
                    let zone = Zone::new(map_spec, i);
                    enemies_zones.push(zone);
                }
            }

            i += 1;
        }

        let heroes_zone = match heroes_zone {
            Some(z) => z,
            None => {
                println!("Heroes zone not found");
                Zone::new(map_spec, 0)
            }
        };

        let header = Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusHead")
            .expect("papyrusHead");

        Self {
            map_spec,
            heroes_zone,
            enemies_zones,
            foliages: Foliages::new(map_spec, app_ctx),
            mana_drops: Default::default(),
            header_bitmap: Rc::new(header),
        }
    }

    pub fn spec(&self) -> MapSpec {
        self.map_spec
    }

    pub fn enemies_zones(&self) -> &[Zone] {
        &self.enemies_zones.as_slice()
    }

    pub fn heroes_zone(&self) -> Zone {
        self.heroes_zone
    }

    pub fn mana_drops_mut(&mut self) -> &mut ManaDrops {
        &mut self.mana_drops
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        cursor: &PlayerCursor,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &EncounterContext,
    ) {
        self.foliages.update(v_screen, app_ctx, game_ctx);
        self.mana_drops.update(v_screen, app_ctx, game_ctx);

        let cursor_position = cursor.position();
        let zone = v_screen.map_spec().get_zone_id(cursor_position.y());
        let location_name = match enc_ctx
            .locations()
            .locations
            .get(zone.location_idx() as usize)
        {
            Some(location) => location.name,
            None => "Unknown Location",
        };
        let zone_level = v_screen.map_spec().get_zone_level(zone);

        let header = self.header_bitmap.clone();
        app_ctx.gfx().defer(move |gfx| {
            gfx.draw(header.as_ref(), 0, 0, BitmapFlip::Unflipped);

            let caption = format!("{}, lvl{}", location_name, zone_level.value());
            let text_width = gfx
                .get_text_width(caption.clone(), None, 0)
                .expect("caption TextWidth");
            const TEXT_PADDING_X: i32 = 20;
            const TEXT_PADDING_Y: i32 = 6;
            gfx.draw_text(
                caption,
                SCREEN_WIDTH_I32 / 2 - (text_width / 2),
                TEXT_PADDING_Y,
            )
            .fine();
        })
    }
}
