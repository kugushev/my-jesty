use crate::app::event::Event;
use crate::app::game::core::character::character_state::CharacterStateSnapshot;
use crate::app::game::core::character::character_stats::CharacterStatsSnapshot;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::encounter::map::zone::Zone;

#[derive(Clone)]
pub enum MainMenuIntent {
    BackToGame,
    HeroInfo(HeroID, CharacterStateSnapshot, CharacterStatsSnapshot),
    EnemyInfo(CharacterStateSnapshot, CharacterStatsSnapshot),
    Event(Event, Zone),
}
