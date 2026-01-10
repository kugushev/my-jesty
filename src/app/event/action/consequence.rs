use crate::app::app_context::AppContext;
use crate::app::game::core::character::character_attribute::CharacterAttribute;
use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use crate::app::game::core::character::Character;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::heroes::hero::Hero;
use crate::utils::SimpleRand;
use core::fmt::{Display, Formatter};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Consequence(pub i8);

pub const HealHero: Consequence = Consequence(0);
pub const HealAll: Consequence = Consequence(1);
pub const OnePotionToHero: Consequence = Consequence(2);
pub const CoupleOfPotionsToHero: Consequence = Consequence(3);
pub const OnePotionToAll: Consequence = Consequence(4);
pub const LvlUpHero: Consequence = Consequence(5);
pub const LvlUpAll: Consequence = Consequence(6);
pub const BonusToHeroSTR: Consequence = Consequence(7);
pub const BonusToHeroAGL: Consequence = Consequence(8);
pub const BonusToHeroINT: Consequence = Consequence(9);
pub const BonusToHeroSTA: Consequence = Consequence(10);
pub const BonusToHeroLCK: Consequence = Consequence(11);
pub const BonusToHeroACC: Consequence = Consequence(12);
pub const BonusToHeroEVS: Consequence = Consequence(13);
pub const BonusToHeroWIS: Consequence = Consequence(14);
pub const DoubleBonusToHeroSTR: Consequence = Consequence(15);
pub const DoubleBonusToHeroAGL: Consequence = Consequence(16);
pub const DoubleBonusToHeroINT: Consequence = Consequence(17);
pub const DoubleBonusToHeroSTA: Consequence = Consequence(18);
pub const DoubleBonusToHeroLCK: Consequence = Consequence(19);
pub const DoubleBonusToHeroACC: Consequence = Consequence(20);
pub const DoubleBonusToHeroEVS: Consequence = Consequence(21);
pub const DoubleBonusToHeroWIS: Consequence = Consequence(22);
pub const BonusToAllSTR: Consequence = Consequence(23);
pub const BonusToAllAGL: Consequence = Consequence(24);
pub const BonusToAllINT: Consequence = Consequence(25);
pub const BonusToAllSTA: Consequence = Consequence(26);
pub const BonusToAllLCK: Consequence = Consequence(27);
pub const BonusToAllACC: Consequence = Consequence(28);
pub const BonusToAllEVS: Consequence = Consequence(29);
pub const BonusToAllWIS: Consequence = Consequence(30);
pub const SmallDamageToHero: Consequence = Consequence(31);
pub const MediumDamageToHero: Consequence = Consequence(32);
pub const CriticalDamageToHero: Consequence = Consequence(33);
pub const SmallDamageToAll: Consequence = Consequence(34);
pub const MediumDamageToAll: Consequence = Consequence(35);
pub const TraumaToHeroSTR: Consequence = Consequence(36);
pub const TraumaToHeroAGL: Consequence = Consequence(37);
pub const TraumaToHeroINT: Consequence = Consequence(38);
pub const TraumaToHeroSTA: Consequence = Consequence(39);
pub const TraumaToHeroLCK: Consequence = Consequence(40);
pub const TraumaToHeroACC: Consequence = Consequence(41);
pub const TraumaToHeroEVS: Consequence = Consequence(42);
pub const TraumaToHeroWIS: Consequence = Consequence(43);
pub const TraumaToAllSTR: Consequence = Consequence(44);
pub const TraumaToAllAGL: Consequence = Consequence(45);
pub const TraumaToAllINT: Consequence = Consequence(46);
pub const TraumaToAllSTA: Consequence = Consequence(47);
pub const TraumaToAllLCK: Consequence = Consequence(48);
pub const TraumaToAllACC: Consequence = Consequence(49);
pub const TraumaToAllEVS: Consequence = Consequence(50);
pub const TraumaToAllWIS: Consequence = Consequence(51);
pub const EnemyKilled: Consequence = Consequence(52);

impl Consequence {
    pub fn random_positive_tier1(random: &mut SimpleRand) -> Consequence {
        let next = random.next_range(0, 8);
        match next {
            0 => HealHero,
            1 => OnePotionToHero,
            2 => LvlUpHero,
            3 => BonusToHeroSTR,
            4 => BonusToHeroAGL,
            5 => BonusToHeroINT,
            6 => BonusToHeroSTA,
            7 => BonusToHeroLCK,
            _ => {
                println!("Unexpected random for random_positive_tier1, return default");
                HealHero
            }
        }
    }

    pub fn random_negative_tier1(random: &mut SimpleRand) -> Consequence {
        let next = random.next_range(0, 8);
        match next {
            0 => SmallDamageToHero,
            1 => MediumDamageToHero,
            2 => SmallDamageToAll,
            3 => TraumaToHeroSTR,
            4 => TraumaToHeroAGL,
            5 => TraumaToHeroINT,
            6 => TraumaToHeroSTA,
            7 => TraumaToHeroLCK,
            _ => {
                println!("Unexpected random for random_positive_tier2, return default");
                HealHero
            }
        }
    }

    pub fn random_positive_tier2(random: &mut SimpleRand) -> Consequence {
        let next = random.next_range(0, 14);
        match next {
            0 => HealAll,
            1 => CoupleOfPotionsToHero,
            2 => OnePotionToAll,
            3 => LvlUpAll,
            4 => DoubleBonusToHeroSTR,
            5 => DoubleBonusToHeroAGL,
            6 => DoubleBonusToHeroINT,
            7 => DoubleBonusToHeroSTA,
            8 => DoubleBonusToHeroLCK,
            9 => BonusToAllSTR,
            10 => BonusToAllAGL,
            11 => BonusToAllINT,
            12 => BonusToAllSTA,
            13 => BonusToAllLCK,
            _ => {
                println!("Unexpected random for random_positive_tier2, return default");
                HealHero
            }
        }
    }

    pub fn random_negative_tier2(random: &mut SimpleRand) -> Consequence {
        let next = random.next_range(0, 8);
        match next {
            0 => MediumDamageToHero,
            1 => CriticalDamageToHero,
            2 => MediumDamageToAll,
            3 => TraumaToAllSTR,
            4 => TraumaToAllAGL,
            5 => TraumaToAllINT,
            6 => TraumaToAllSTA,
            7 => TraumaToAllLCK,
            _ => {
                println!("Unexpected random for random_negative_tier2, return default");
                HealHero
            }
        }
    }

    pub fn random_battle(random: &mut SimpleRand) -> Consequence {
        EnemyKilled
    }

    pub fn apply_to_hero(
        &self,
        hero: &mut Hero,
        app_ctx: &mut AppContext,
        _enc_ctx: &mut EncounterContext,
    ) {
        let character = hero.character_mut();
        match *self {
            HealHero => {
                let amount = character.state().max_hp();
                character.state_mut().heal(amount)
            }
            OnePotionToHero => hero.items_mut().add_hp_potion(),
            CoupleOfPotionsToHero => {
                let items = hero.items_mut();
                items.add_hp_potion();
                items.add_hp_potion();
            }
            LvlUpHero => {
                let stats_ref = character.stats();
                let mut stats = stats_ref.borrow_mut();
                let current = stats.level();
                stats.set_level(app_ctx.random(), current.increment());
            }
            BonusToHeroSTR => apply_to_attribute(character, STR, 1),
            BonusToHeroAGL => apply_to_attribute(character, AGL, 1),
            BonusToHeroINT => apply_to_attribute(character, INT, 1),
            BonusToHeroSTA => apply_to_attribute(character, STA, 1),
            BonusToHeroLCK => apply_to_attribute(character, LCK, 1),
            BonusToHeroACC => apply_to_attribute(character, ACC, 1),
            BonusToHeroEVS => apply_to_attribute(character, EVS, 1),
            BonusToHeroWIS => apply_to_attribute(character, WIS, 1),
            DoubleBonusToHeroSTR => apply_to_attribute(character, STR, 2),
            DoubleBonusToHeroAGL => apply_to_attribute(character, AGL, 2),
            DoubleBonusToHeroINT => apply_to_attribute(character, INT, 2),
            DoubleBonusToHeroSTA => apply_to_attribute(character, STA, 2),
            DoubleBonusToHeroLCK => apply_to_attribute(character, LCK, 2),
            DoubleBonusToHeroACC => apply_to_attribute(character, ACC, 2),
            DoubleBonusToHeroEVS => apply_to_attribute(character, EVS, 2),
            DoubleBonusToHeroWIS => apply_to_attribute(character, WIS, 2),
            SmallDamageToHero => character.state_mut().apply_direct_damage(3),
            MediumDamageToHero => character.state_mut().apply_direct_damage(8),
            CriticalDamageToHero => character.state_mut().apply_direct_damage(15),
            TraumaToHeroSTR => apply_to_attribute(character, STR, -1),
            TraumaToHeroAGL => apply_to_attribute(character, AGL, -1),
            TraumaToHeroINT => apply_to_attribute(character, INT, -1),
            TraumaToHeroSTA => apply_to_attribute(character, STA, -1),
            TraumaToHeroLCK => apply_to_attribute(character, LCK, -1),
            TraumaToHeroACC => apply_to_attribute(character, ACC, -1),
            TraumaToHeroEVS => apply_to_attribute(character, EVS, -1),
            TraumaToHeroWIS => apply_to_attribute(character, WIS, -1),
            _ => {}
        }
    }

    pub fn apply_to_enemy(&self, target: &mut Character) {
        match *self {
            EnemyKilled => {
                let target_hp = target.state_mut().max_hp();
                target.state_mut().apply_direct_damage(target_hp as i32 * 2);
            }
            _ => {}
        }
    }

    pub fn apply_to_all<'a>(
        &self,
        heroes: &mut [Hero],
        app_ctx: &mut AppContext,
        _enc_ctx: &mut EncounterContext,
    ) {
        for hero in heroes {
            let character = hero.character_mut();
            match *self {
                HealAll => {
                    let amount = character.state().max_hp();
                    character.state_mut().heal(amount)
                }
                OnePotionToAll => {
                    hero.items_mut().add_hp_potion();
                }
                LvlUpAll => {
                    let stats_ref = character.stats();
                    let mut stats = stats_ref.borrow_mut();
                    let current = stats.level();
                    stats.set_level(app_ctx.random(), current.increment());
                }
                BonusToAllSTR => apply_to_attribute(character, STR, 1),
                BonusToAllAGL => apply_to_attribute(character, AGL, 1),
                BonusToAllINT => apply_to_attribute(character, INT, 1),
                BonusToAllSTA => apply_to_attribute(character, STA, 1),
                BonusToAllLCK => apply_to_attribute(character, LCK, 1),
                BonusToAllACC => apply_to_attribute(character, ACC, 1),
                BonusToAllEVS => apply_to_attribute(character, EVS, 1),
                BonusToAllWIS => apply_to_attribute(character, WIS, 1),
                SmallDamageToAll => character.state_mut().apply_direct_damage(3),
                MediumDamageToAll => character.state_mut().apply_direct_damage(8),
                TraumaToAllSTR => apply_to_attribute(character, STR, -1),
                TraumaToAllAGL => apply_to_attribute(character, AGL, -1),
                TraumaToAllINT => apply_to_attribute(character, INT, -1),
                TraumaToAllSTA => apply_to_attribute(character, STA, -1),
                TraumaToAllLCK => apply_to_attribute(character, LCK, -1),
                TraumaToAllACC => apply_to_attribute(character, ACC, -1),
                TraumaToAllEVS => apply_to_attribute(character, EVS, -1),
                TraumaToAllWIS => apply_to_attribute(character, WIS, -1),
                _ => {}
            }
        }
    }
}

impl Display for Consequence {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match *self {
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
            BonusToHeroACC => write!(f, "Bonus hero ACC"),
            BonusToHeroEVS => write!(f, "Bonus hero EVS"),
            BonusToHeroWIS => write!(f, "Bonus hero WIS"),
            DoubleBonusToHeroSTR => write!(f, "Double bonus to hero STR"),
            DoubleBonusToHeroAGL => write!(f, "Double bonus to hero AGL"),
            DoubleBonusToHeroINT => write!(f, "Double bonus to hero INT"),
            DoubleBonusToHeroSTA => write!(f, "Double bonus to hero STA"),
            DoubleBonusToHeroLCK => write!(f, "Double bonus to hero LCK"),
            DoubleBonusToHeroACC => write!(f, "Double bonus to hero ACC"),
            DoubleBonusToHeroEVS => write!(f, "Double bonus to hero EVS"),
            DoubleBonusToHeroWIS => write!(f, "Double bonus to hero WIS"),
            BonusToAllSTR => write!(f, "Bonus all STR"),
            BonusToAllAGL => write!(f, "Bonus all AGL"),
            BonusToAllINT => write!(f, "Bonus all INT"),
            BonusToAllSTA => write!(f, "Bonus all STA"),
            BonusToAllLCK => write!(f, "Bonus all LCK"),
            BonusToAllACC => write!(f, "Bonus all ACC"),
            BonusToAllEVS => write!(f, "Bonus all EVS"),
            BonusToAllWIS => write!(f, "Bonus all WIS"),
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
            TraumaToHeroACC => write!(f, "Trauma to hero ACC"),
            TraumaToHeroEVS => write!(f, "Trauma to hero EVS"),
            TraumaToHeroWIS => write!(f, "Trauma to hero WIS"),
            TraumaToAllSTR => write!(f, "Trauma to all STR"),
            TraumaToAllAGL => write!(f, "Trauma to all AGL"),
            TraumaToAllINT => write!(f, "Trauma to all INT"),
            TraumaToAllSTA => write!(f, "Trauma to all STA"),
            TraumaToAllLCK => write!(f, "Trauma to all LCK"),
            TraumaToAllACC => write!(f, "Trauma to all ACC"),
            TraumaToAllEVS => write!(f, "Trauma to all EVS"),
            TraumaToAllWIS => write!(f, "Trauma to all WIS"),
            EnemyKilled => write!(f, "An enemy killed"),
            _ => Ok(()),
        }
    }
}

fn apply_to_attribute(character: &mut Character, attribute: CharacterAttribute, value: i32) {
    let stats_ref = character.stats();
    let mut stats = stats_ref.borrow_mut();
    stats.change_attribute(attribute, value);
}
