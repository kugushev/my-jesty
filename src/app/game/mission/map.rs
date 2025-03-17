pub mod mana_drops;
pub mod zone;

use crate::app::app_context::AppContext;
use crate::app::campaign::CampaignMission;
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

const HEROES_ZONE: usize = 0;

impl Map {
    pub fn new(
        campaign_mission: &CampaignMission,
        map_spec: MapSpec,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) -> Self {
        let zones = campaign_mission
            .spec
            .zones
            .iter()
            .enumerate()
            .map(|(i, z)| Zone::new(map_spec, i, z.level, z.units))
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
        let not_heroes = HEROES_ZONE + 1;
        &self.zones[not_heroes..self.zones.len()]
    }

    pub fn heroes_zone(&self) -> Zone {
        self.zones[HEROES_ZONE]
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
