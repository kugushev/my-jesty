use crate::app::app_context::AppContext;
use crate::app::game::core::character::character_attribute::CharacterAttribute;
use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use crate::app::game::core::character::Character;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::heroes_info::hero_skill::HeroSkill;
use crate::app::game::encounter::deck::Deck;
use alloc::vec::Vec;
use core::fmt::{Display, Formatter};
use serde::{Deserialize, Serialize};
use Consequence::*;

#[derive(Clone, Serialize, Deserialize)]
pub enum Consequence {
}

pub const HealHero: i32 = 42;
pub const HealAll: i32 = 42;
pub const OnePotionToHero: i32 = 42;
pub const CoupleOfPotionsToHero: i32 = 42;
pub const OnePotionToAll: i32 = 42;
pub const LvlUpHero: i32 = 42;
pub const LvlUpAll: i32 = 42;
pub const BonusToHeroSTR: i32 = 42;
pub const BonusToHeroAGL: i32 = 42;
pub const BonusToHeroINT: i32 = 42;
pub const BonusToHeroSTA: i32 = 42;
pub const BonusToHeroLCK: i32 = 42;
pub const DoubleBonusToHeroSTR: i32 = 42;
pub const DoubleBonusToHeroAGL: i32 = 42;
pub const DoubleBonusToHeroINT: i32 = 42;
pub const DoubleBonusToHeroSTA: i32 = 42;
pub const DoubleBonusToHeroLCK: i32 = 42;
pub const BonusToAllSTR: i32 = 42;
pub const BonusToAllAGL: i32 = 42;
pub const BonusToAllINT: i32 = 42;
pub const BonusToAllSTA: i32 = 42;
pub const BonusToAllLCK: i32 = 42;
pub const SmallDamageToHero: i32 = 42;
pub const MediumDamageToHero: i32 = 42;
pub const CriticalDamageToHero: i32 = 42;
pub const SmallDamageToAll: i32 = 42;
pub const MediumDamageToAll: i32 = 42;
pub const TraumaToHeroSTR: i32 = 42;
pub const TraumaToHeroAGL: i32 = 42;
pub const TraumaToHeroINT: i32 = 42;
pub const TraumaToHeroSTA: i32 = 42;
pub const TraumaToHeroLCK: i32 = 42;
pub const TraumaToAllSTR: i32 = 42;
pub const TraumaToAllAGL: i32 = 42;
pub const TraumaToAllINT: i32 = 42;
pub const TraumaToAllSTA: i32 = 42;
pub const TraumaToAllLCK: i32 = 42;