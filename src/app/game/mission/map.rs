pub mod mana_drops;
pub mod zone;

use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::VScreen;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::foliages::Foliages;
use crate::app::game::mission::map::mana_drops::ManaDrops;
use crate::app::game::mission::map::zone::Zone;
use alloc::vec::Vec;

pub struct Map {
    map_spec: MapSpec,
    zones: Vec<Zone>,
    foliages: Foliages,
    mana_drops: ManaDrops,
}

impl Map {
    pub fn new(map_spec: MapSpec, app_ctx: &mut AppContext, game_ctx: &mut GameContext) -> Self {
        let zones = (0..map_spec.zones())
            .map(|i| Zone::new(map_spec, i))
            .collect();

        Self {
            map_spec,
            zones,
            foliages: Foliages::new(map_spec, app_ctx, game_ctx),
            mana_drops: Default::default(),
        }
    }

    pub fn spec(&self) -> MapSpec {
        self.map_spec
    }

    pub fn enemies_zones(&self) -> &[Zone] {
        &self.zones[1..self.zones.len() - 1]
    }

    pub fn heroes_zone(&self) -> Zone {
        self.zones[0]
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
