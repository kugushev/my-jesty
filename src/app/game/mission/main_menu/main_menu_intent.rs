use crate::app::game::common::character::character_state::CharacterStateSnapshot;
use crate::app::game::common::character::character_stats::CharacterStatsSnapshot;
use crate::app::game::common::heroes_info::hero_id::HeroID;

#[derive(Default, Copy, Clone)]
pub enum MainMenuIntent {
    #[default]
    NotSpecified,
    BackToGame,
    HeroInfo(HeroID, CharacterStateSnapshot, CharacterStatsSnapshot),
    EnemyInfo(CharacterStateSnapshot, CharacterStatsSnapshot),
}
