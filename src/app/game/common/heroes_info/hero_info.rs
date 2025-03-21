use crate::app::game::common::character::character_class::CharacterClass;
use crate::app::game::common::character::character_stats::{
    CharacterStats, CharacterStatsSnapshot,
};
use crate::app::game::common::heroes_info::hero_id::HeroID;

#[derive(Copy, Clone)]
pub struct HeroInfo {
    id: HeroID,
    class: CharacterClass,
    stats: CharacterStatsSnapshot,
}

impl HeroInfo {
    pub(super) fn gen(id: HeroID, class: CharacterClass) -> Self {
        Self::new(id, class, &CharacterStats::new(class))
    }

    pub fn new(id: HeroID, class: CharacterClass, stats: &CharacterStats) -> Self {
        Self {
            id,
            class,
            stats: stats.snapshot(),
        }
    }

    pub fn id(&self) -> HeroID {
        self.id
    }

    pub fn class(&self) -> CharacterClass {
        self.class
    }

    pub fn stats(&self) -> CharacterStatsSnapshot {
        self.stats
    }
}
