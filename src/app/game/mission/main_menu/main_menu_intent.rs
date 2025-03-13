use crate::app::game::character::character_state::CharacterStateSummary;
use crate::app::game::mission::heroes::hero::hero_id::HeroID;

#[derive(Default, Copy, Clone)]
pub enum MainMenuIntent {
    #[default]
    NotSpecified,
    BackToGame,
    HeroInfo(HeroID, CharacterStateSummary),
    EnemyInfo(CharacterStateSummary),
}
