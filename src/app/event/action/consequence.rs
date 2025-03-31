use crate::app::app_context::AppContext;
use crate::app::game::common::character::character_stats::CharacterStatsEnum;
use crate::app::game::common::character::character_stats::CharacterStatsEnum::*;
use crate::app::game::common::character::Character;
use crate::app::game::common::heroes_info::hero_id::HeroID;
use crate::app::game::common::heroes_info::hero_skill::HeroSkill;
use crate::app::game::mission::deck::Deck;
use alloc::vec::Vec;
use core::fmt::{Display, Formatter};
use serde::{Deserialize, Serialize};
use Consequence::*;

#[derive(Clone, Serialize, Deserialize)]
pub enum Consequence {
    HealHero,
    HealAll,
    OnePotionToHero,
    CoupleOfPotionsToHero,
    OnePotionToAll,
    LvlUpHero,
    LvlUpAll,
    BonusToHeroSTR,
    BonusToHeroAGL,
    BonusToHeroINT,
    BonusToHeroSTA,
    BonusToHeroLCK,
    DoubleBonusToHeroSTR,
    DoubleBonusToHeroAGL,
    DoubleBonusToHeroINT,
    DoubleBonusToHeroSTA,
    DoubleBonusToHeroLCK,
    BonusToAllSTR,
    BonusToAllAGL,
    BonusToAllINT,
    BonusToAllSTA,
    BonusToAllLCK,
    SmallDamageToHero,
    MediumDamageToHero,
    CriticalDamageToHero,
    SmallDamageToAll,
    MediumDamageToAll,
    TraumaToHeroSTR,
    TraumaToHeroAGL,
    TraumaToHeroINT,
    TraumaToHeroSTA,
    TraumaToHeroLCK,
    TraumaToAllSTR,
    TraumaToAllAGL,
    TraumaToAllINT,
    TraumaToAllSTA,
    TraumaToAllLCK,
}

impl Consequence {
    pub fn apply_to_hero(
        &self,
        character: &mut Character,
        deck: &mut Deck,
        hero_id: HeroID,
        app_ctx: &mut AppContext,
    ) {
        match self {
            HealHero => {
                let amount = character.state().max_hp();
                character.state_mut().heal(amount)
            }
            OnePotionToHero => deck.push(hero_id, HeroSkill::Heal),
            CoupleOfPotionsToHero => {
                deck.push(hero_id, HeroSkill::Heal);
                deck.push(hero_id, HeroSkill::Heal);
            }
            LvlUpHero => {
                let stats_ref = character.stats();
                let mut stats = stats_ref.borrow_mut();
                let current = stats.level();
                stats.set_level(app_ctx.random(), current + 1);
            }
            BonusToHeroSTR => apply_to_attribute(character, STR, 1),
            BonusToHeroAGL => apply_to_attribute(character, AGL, 1),
            BonusToHeroINT => apply_to_attribute(character, INT, 1),
            BonusToHeroSTA => apply_to_attribute(character, STA, 1),
            BonusToHeroLCK => apply_to_attribute(character, LCK, 1),
            DoubleBonusToHeroSTR => apply_to_attribute(character, STR, 2),
            DoubleBonusToHeroAGL => apply_to_attribute(character, AGL, 2),
            DoubleBonusToHeroINT => apply_to_attribute(character, INT, 2),
            DoubleBonusToHeroSTA => apply_to_attribute(character, STA, 2),
            DoubleBonusToHeroLCK => apply_to_attribute(character, LCK, 2),
            SmallDamageToHero => character.state_mut().apply_direct_damage(3),
            MediumDamageToHero => character.state_mut().apply_direct_damage(8),
            CriticalDamageToHero => character.state_mut().apply_direct_damage(15),
            TraumaToHeroSTR => apply_to_attribute(character, STR, -1),
            TraumaToHeroAGL => apply_to_attribute(character, AGL, -1),
            TraumaToHeroINT => apply_to_attribute(character, INT, -1),
            TraumaToHeroSTA => apply_to_attribute(character, STA, -1),
            TraumaToHeroLCK => apply_to_attribute(character, LCK, -1),
            HealAll | OnePotionToAll | LvlUpAll | BonusToAllSTR | BonusToAllAGL | BonusToAllINT
            | BonusToAllSTA | BonusToAllLCK | SmallDamageToAll | MediumDamageToAll
            | TraumaToAllSTR | TraumaToAllAGL | TraumaToAllINT | TraumaToAllSTA
            | TraumaToAllLCK => {}
        }
    }

    pub fn apply_to_all<'a>(
        &self,
        heroes: &mut Vec<(HeroID, &'a mut Character)>,
        deck: &mut Deck,
        app_ctx: &mut AppContext,
    ) {
        for (hero_id, character) in heroes {
            match self {
                HealAll => {
                    let amount = character.state().max_hp();
                    character.state_mut().heal(amount)
                }
                OnePotionToAll => deck.push(*hero_id, HeroSkill::Heal),
                LvlUpAll => {
                    let stats_ref = character.stats();
                    let mut stats = stats_ref.borrow_mut();
                    let current = stats.level();
                    stats.set_level(app_ctx.random(), current + 1);
                }
                BonusToAllSTR => apply_to_attribute(character, STR, 1),
                BonusToAllAGL => apply_to_attribute(character, AGL, 1),
                BonusToAllINT => apply_to_attribute(character, INT, 1),
                BonusToAllSTA => apply_to_attribute(character, STA, 1),
                BonusToAllLCK => apply_to_attribute(character, LCK, 1),
                SmallDamageToAll => character.state_mut().apply_direct_damage(3),
                MediumDamageToAll => character.state_mut().apply_direct_damage(8),
                TraumaToAllSTR => apply_to_attribute(character, STR, -1),
                TraumaToAllAGL => apply_to_attribute(character, AGL, -1),
                TraumaToAllINT => apply_to_attribute(character, INT, -1),
                TraumaToAllSTA => apply_to_attribute(character, STA, -1),
                TraumaToAllLCK => apply_to_attribute(character, LCK, -1),
                HealHero
                | OnePotionToHero
                | CoupleOfPotionsToHero
                | LvlUpHero
                | BonusToHeroSTR
                | BonusToHeroAGL
                | BonusToHeroINT
                | BonusToHeroSTA
                | BonusToHeroLCK
                | DoubleBonusToHeroSTR
                | DoubleBonusToHeroAGL
                | DoubleBonusToHeroINT
                | DoubleBonusToHeroSTA
                | DoubleBonusToHeroLCK
                | SmallDamageToHero
                | MediumDamageToHero
                | CriticalDamageToHero
                | TraumaToHeroSTR
                | TraumaToHeroAGL
                | TraumaToHeroINT
                | TraumaToHeroSTA
                | TraumaToHeroLCK => {}
            }
        }
    }
}

impl Display for Consequence {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            HealHero => write!(f, "Heal hero"),
            HealAll => write!(f, "Heal all"),
            OnePotionToHero => write!(f, "One potion to hero"),
            CoupleOfPotionsToHero => write!(f, "Couple of potions to hero"),
            OnePotionToAll => write!(f, "One potion to all"),
            LvlUpHero => write!(f, "LvlUp hero"),
            LvlUpAll => write!(f, "LvlUp all"),
            BonusToHeroSTR => write!(f, "Bonus hero STR"),
            BonusToHeroAGL => write!(f, "Bonus hero AGL"),
            BonusToHeroINT => write!(f, "Bonus hero INT"),
            BonusToHeroSTA => write!(f, "Bonus hero STA"),
            BonusToHeroLCK => write!(f, "Bonus hero LCK"),
            DoubleBonusToHeroSTR => write!(f, "Double bonus to hero STR"),
            DoubleBonusToHeroAGL => write!(f, "Double bonus to hero AGL"),
            DoubleBonusToHeroINT => write!(f, "Double bonus to hero INT"),
            DoubleBonusToHeroSTA => write!(f, "Double bonus to hero STA"),
            DoubleBonusToHeroLCK => write!(f, "Double bonus to hero LCK"),
            BonusToAllSTR => write!(f, "Bonus all STR"),
            BonusToAllAGL => write!(f, "Bonus all AGL"),
            BonusToAllINT => write!(f, "Bonus all INT"),
            BonusToAllSTA => write!(f, "Bonus all STA"),
            BonusToAllLCK => write!(f, "Bonus all LCK"),
            SmallDamageToHero => write!(f, "Small damage to hero"),
            MediumDamageToHero => write!(f, "Medium damage to hero"),
            CriticalDamageToHero => write!(f, "Critical damage to hero"),
            SmallDamageToAll => write!(f, "Small damage to all"),
            MediumDamageToAll => write!(f, "Medium damage to all"),
            TraumaToHeroSTR => write!(f, "Trauma to hero STR"),
            TraumaToHeroAGL => write!(f, "Trauma to hero AGL"),
            TraumaToHeroINT => write!(f, "Trauma to hero INT"),
            TraumaToHeroSTA => write!(f, "Trauma to hero STA"),
            TraumaToHeroLCK => write!(f, "Trauma to hero LCK"),
            TraumaToAllSTR => write!(f, "Trauma to all STR"),
            TraumaToAllAGL => write!(f, "Trauma to all AGL"),
            TraumaToAllINT => write!(f, "Trauma to all INT"),
            TraumaToAllSTA => write!(f, "Trauma to all STA"),
            TraumaToAllLCK => write!(f, "Trauma to all LCK"),
        }
    }
}

fn apply_to_attribute(character: &mut Character, attribute: CharacterStatsEnum, value: i32) {
    let stats_ref = character.stats();
    let mut stats = stats_ref.borrow_mut();
    stats.change_attribute(attribute, value);
}
