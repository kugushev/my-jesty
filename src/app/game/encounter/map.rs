pub mod mana_drops;
pub mod zone;

use crate::app::app_context::AppContext;
use crate::app::campaign::location_kind::LocationKind;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::VScreen;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::foliages::Foliages;
use crate::app::game::encounter::map::mana_drops::ManaDrops;
use crate::app::game::encounter::map::zone::Zone;
use crate::app::game::game_context::GameContext;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

pub struct Map {
    map_spec: MapSpec,
    heroes_zone: Zone,
    enemies_zones: Vec<Zone>,
    foliages: Foliages,
    mana_drops: ManaDrops,
}

impl Map {
    pub fn new(
        enc_ctx: &EncounterContext,
        map_spec: MapSpec,
        app_ctx: &mut AppContext,
    ) -> Result<Self, String> {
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
            None => return Err("Heroes zone not found".to_string()),
        };

        Ok(Self {
            map_spec,
            heroes_zone,
            enemies_zones,
            foliages: Foliages::new(map_spec, app_ctx),
            mana_drops: Default::default(),
        })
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
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        self.foliages.update(v_screen, app_ctx, game_ctx);
        self.mana_drops.update(v_screen, app_ctx, game_ctx);
    }
}
