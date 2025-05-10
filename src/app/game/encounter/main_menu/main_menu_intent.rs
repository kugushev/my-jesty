use crate::app::campaign::location::Location;
use crate::app::event::Event;
use crate::app::game::core::character::character_state::CharacterStateSnapshot;
use crate::app::game::core::character::character_stats::CharacterStatsSnapshot;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::encounter::map::zone::Zone;
use crate::app::game::encounter::map::zone::zone_id::ZoneId;

pub enum MainMenuIntent {
    BackToGame,
    HeroInfo(HeroID, CharacterStateSnapshot, CharacterStatsSnapshot),
    EnemyInfo(CharacterStateSnapshot, CharacterStatsSnapshot),
    ZoneInfo(ZoneId, Location),
    Event(Event, Zone),
    BattleLog,
    Skills
}
