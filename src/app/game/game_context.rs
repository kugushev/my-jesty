mod missions_tracker;
mod missions_tracker_ref_bundle;
pub mod next_mission;

use crate::app::campaign::Campaign;
use crate::app::game::core::character::character_view::character_view_registry::CharacterViewRegistry;
use crate::app::game::game_context::missions_tracker::MissionsTracker;
use crate::app::game::game_context::missions_tracker_ref_bundle::MissionsTrackerRefBundle;
use crate::app::game::game_state::GameStateIntent;
use alloc::string::{String, ToString};
use crate::app::hardcode::adventure::Adventure;

pub struct GameContext {
    campaign: Campaign,
    character_view_registry: CharacterViewRegistry,
    id_counter: i32,
    missions_tracker: MissionsTracker,
    next_game_state: Option<GameStateIntent>,
}

impl GameContext {
    pub fn new(campaign: Campaign) -> Self {
        let first_mission = campaign.first_mission_id();
        Self {
            campaign,
            character_view_registry: Default::default(),
            id_counter: 0,
            missions_tracker: MissionsTracker::new(first_mission),
            next_game_state: None,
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

    pub(super) fn next_id(&mut self) -> i32 {
        self.id_counter += 1;
        self.id_counter
    }

    pub(super) fn after_update(&mut self) -> Option<GameStateIntent> {
        self.next_game_state.take()
    }
}
