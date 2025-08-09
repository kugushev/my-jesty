mod missions_tracker;
mod missions_tracker_ref_bundle;
pub mod next_mission;

use crate::app::campaign::Campaign;
use crate::app::game::core::character::character_view::character_view_registry::CharacterViewRegistry;
use crate::app::game::core::heroes_info::HeroesInfo;
use crate::app::game::core::magic::Magic;
use crate::app::game::game_context::missions_tracker::MissionsTracker;
use crate::app::game::game_context::missions_tracker_ref_bundle::MissionsTrackerRefBundle;
use crate::app::game::game_state::GameStateIntent;

pub struct GameContext {
    campaign: Campaign,
    character_view_registry: CharacterViewRegistry,
    missions_tracker: MissionsTracker,
    next_game_state: Option<GameStateIntent>,
    heroes: HeroesInfo,
    magic: Magic,
}

impl GameContext {
    pub fn new(campaign: Campaign, heroes: HeroesInfo) -> Self {
        let first_mission = campaign.first_mission_id();
        Self {
            campaign,
            character_view_registry: Default::default(),
            missions_tracker: MissionsTracker::new(first_mission),
            next_game_state: None,
            magic: Magic::default(),
            heroes,
        }
    }

    pub(super) fn campaign(&self) -> &Campaign {
        &self.campaign
    }

    pub(super) fn missions_tracker(&mut self) -> MissionsTrackerRefBundle {
        MissionsTrackerRefBundle::new(&mut self.missions_tracker, &self.campaign)
    }

    pub(super) fn open_game_scene(&mut self, intent: GameStateIntent) {
        if let Some(_) = &self.next_game_state {
            println!("Warn: game intent is already added");
            return;
        }

        self.next_game_state = Some(intent);
    }

    pub(super) fn character_view_registry(&mut self) -> &mut CharacterViewRegistry {
        &mut self.character_view_registry
    }

    pub(super) fn after_update(&mut self) -> Option<GameStateIntent> {
        self.next_game_state.take()
    }

    pub(super) fn heroes(&self) -> &HeroesInfo {
        &self.heroes
    }

    pub(super) fn magic(&self) -> &Magic {
        &self.magic
    }

    pub(super) fn magic_mut(&mut self) -> &mut Magic {
        &mut self.magic
    }
}
