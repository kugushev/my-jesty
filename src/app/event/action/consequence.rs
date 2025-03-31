use crate::app::app_context::AppContext;
use crate::app::game::common::character::character_stats::CharacterStatsEnum;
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
    DamageToHeroAttribute(CharacterStatsEnum, i32),
    DamageToAllAttribute(CharacterStatsEnum, i32),
}

impl Consequence {
    pub fn apply_to_hero(
        &self,
        selected_hero: &mut Character,
        deck: &mut Deck,
        hero_id: HeroID,
        app_ctx: &mut AppContext,
    ) {
        match self {
            HealHero => {
                let amount = selected_hero.state().max_hp();
                selected_hero.state_mut().heal(amount)
            }
            PotionsToHero(count) => {
                for _ in 0..*count {
                    deck.push(hero_id, HeroSkill::Heal)
                }
            }
            LvlUpToHero(ups) => {
                let stats_ref = selected_hero.stats();
                let mut stats = stats_ref.borrow_mut();
                let current = stats.level();
                stats.set_level(app_ctx.random(), current + ups);
            }
            BonusToHeroAttribute(attribute, value) => {
                let stats_ref = selected_hero.stats();
                let mut stats = stats_ref.borrow_mut();
                stats.change_attribute(*attribute, *value);
            }
            DamageToHero(amount) => {
                selected_hero.state_mut().apply_direct_damage(*amount);
            }
            DamageToHeroAttribute(attribute, value) => {
                let stats_ref = selected_hero.stats();
                let mut stats = stats_ref.borrow_mut();
                stats.change_attribute(*attribute, -*value);
            }
            // all
            None
            | HealAll
            | PotionsToAll(_)
            | LvlUpAll(_)
            | BonusToAllAttribute(_, _)
            | DamageToAll(_)
            | DamageToAllAttribute(_, _) => {}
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
                PotionsToAll(count) => {
                    for _ in 0..*count {
                        deck.push(*hero_id, HeroSkill::Heal)
                    }
                }
                LvlUpAll(ups) => {
                    let stats_ref = character.stats();
                    let mut stats = stats_ref.borrow_mut();
                    let current = stats.level();
                    stats.set_level(app_ctx.random(), current + ups);
                }
                BonusToAllAttribute(attribute, value) => {
                    let stats_ref = character.stats();
                    let mut stats = stats_ref.borrow_mut();
                    stats.change_attribute(*attribute, *value);
                }
                DamageToAll(amount) => {
                    character.state_mut().apply_direct_damage(*amount);
                }
                DamageToAllAttribute(attribute, value) => {
                    let stats_ref = character.stats();
                    let mut stats = stats_ref.borrow_mut();
                    stats.change_attribute(*attribute, -*value);
                }

                // hero
                None
                | HealHero
                | PotionsToHero(_)
                | LvlUpToHero(_)
                | BonusToHeroAttribute(_, _)
                | DamageToHero(_)
                | DamageToHeroAttribute(_, _) => {}
            }
        }
    }
}

impl Display for Consequence {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            // positive
            None => write!(f, "None"),
            HealHero => write!(f, "Heal Hero"),
            HealAll => write!(f, "Heal All Heroes"),
            PotionsToHero(count) => write!(f, "Get Potions to Hero {}", count),
            PotionsToAll(count) => write!(f, "Get Potions to All Heroes {}", count),
            LvlUpToHero(up) => write!(f, "Level Up to Hero, {} levels", up),
            LvlUpAll(up) => write!(f, "Level Up to All Heroes, {} levels", up),
            BonusToHeroAttribute(attribute, value) => {
                write!(f, "Bonus To Hero {} +{}", attribute, value)
            }
            BonusToAllAttribute(attribute, value) => {
                write!(f, "Bonus To All Heroes {} +{}", attribute, value)
            }

            // negative
            DamageToHero(amount) => write!(f, "Damage To Hero {}", amount),
            DamageToAll(amount) => write!(f, "Damage To All Heroes {}", amount),
            DamageToHeroAttribute(attribute, value) => {
                write!(f, "Damage To Hero {} -{}", attribute, value)
            }
            DamageToAllAttribute(attribute, value) => {
                write!(f, "Damage To All Heroes {} -{}", attribute, value)
            }
        }
    }
}
