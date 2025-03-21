use crate::app::campaign::{Campaign, CampaignMission};
use crate::app::game::common::character::character_view::character_view_registry::CharacterViewRegistry;
use crate::app::game::game_state::GameStateIntent;
use alloc::rc::Rc;

pub struct GameContext {
    campaign: Rc<Campaign>,
    character_view_registry: CharacterViewRegistry,
    id_counter: i32,
    completed_missions: usize,
    next_game_state: Option<GameStateIntent>,
}

impl GameContext {
    pub fn new(campaign: Campaign) -> GameContext {
        Self {
            campaign: Rc::new(campaign),
            character_view_registry: Default::default(),
            id_counter: 0,
            completed_missions: 0,
            next_game_state: None,
        }
    }

    pub(super) fn incomplete_mission(&self) -> Option<CampaignMission> {
        if self.campaign.missions.len() <= self.completed_missions {
            return None;
        }

        Some(self.campaign.missions[self.completed_missions].clone())
    }

    pub(super) fn complete_mission(&mut self) {
        self.completed_missions += 1;
    }

    pub(super) fn open_game_scene(&mut self, intent: GameStateIntent) {
        if let Some(_) = &self.next_game_state {
            println!("Warn: game intent is already added");
            return;
        }

        self.next_game_state = Some(intent);
    }

    pub(super) fn campaign(&self) -> Rc<Campaign> {
        Rc::clone(&self.campaign)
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
