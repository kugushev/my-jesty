use crate::app::game::mission::player_squad::hero::hero_id::HeroID;

#[derive(Default, Copy, Clone)]
pub enum MainMenuIntent {
    #[default]
    NotSpecified,
    BackToGame,
    Inventory(HeroID),
}

impl MainMenuIntent {
    pub fn back_to_game(&mut self) {
        *self = MainMenuIntent::BackToGame;
    }
    pub fn open_inventory(&mut self, hero_id: HeroID) {
        *self = MainMenuIntent::Inventory(hero_id);
    }
}
