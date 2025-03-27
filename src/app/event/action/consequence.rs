use crate::app::game::common::character::character_stats::CharacterStatsEnum;

#[derive(Clone)]
pub enum Consequence {
    None,

    // positive
    HealHero,
    HealAll,
    PotionsToHero(i32),
    PotionsToAll(i32),
    LvlUpToHero(i32),
    LvlUpAll(i32),
    BonusToHeroAttribute(CharacterStatsEnum, i32),
    BonusToAllAttribute(CharacterStatsEnum, i32),

    // negative
    DamageToHero(i32),
    DamageToAll(i32),
    EnemiesSpawn(i32),
    DamageToHeroAttribute(CharacterStatsEnum, i32),
    DamageToAllAttribute(CharacterStatsEnum, i32),
}
