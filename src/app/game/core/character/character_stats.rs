mod character_feats;

use crate::app::game::core::attack::attack_kind::AttackKind;
use crate::app::game::core::attack::damage::{Damage, DamageKind};
use crate::app::game::core::character::character_attribute::CharacterAttribute;
use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::core::character::character_stats::character_feats::CharacterFeats;
use crate::app::game::core::level::Level;
use crate::utils::SimpleRand;
use CharacterClass::*;

pub struct CharacterStats {
    class: CharacterClass,
    feats: CharacterFeats,
    level: Level,
    str: i32,
    agl: i32,
    int: i32,
    sta: i32,
    lck: i32,
    acc: i32,
    evs: i32,
    wis: i32,
}

#[derive(Copy, Clone, Debug)]
pub struct CharacterStatsSnapshot {
    pub class: CharacterClass,
    pub level: Level,
    pub str: i32,
    pub agl: i32,
    pub int: i32,
    pub sta: i32,
    pub lck: i32,
    pub acc: i32,
    pub evs: i32,
    pub wis: i32,
    pub max_hp: u32,
}

impl CharacterStats {
    pub(crate) fn new(
        class: CharacterClass,
        random: &mut SimpleRand,
        level: Level,
    ) -> CharacterStats {
        let mut stats = CharacterStats {
            class,
            feats: CharacterFeats::new(class, random),
            level: Level::first(),
            str: 0,
            agl: 0,
            int: 0,
            sta: 0,
            lck: 0,
            acc: 0,
            evs: 0,
            wis: 0,
        };
        match class {
            Barbarian => {
                stats.str = 1;
                stats.acc = 1;
            }
            Rogue => {
                stats.agl = 1;
                stats.lck = 1;
            }
            Witch => {
                stats.int = 2;
            }
            Warrior => {
                stats.str = 1;
                stats.agl = 1;
            }
            Priest => {
                stats.str = 1;
                stats.int = 1;
            }
            Ranger => {
                stats.agl = 1;
                stats.int = 1;
            }
            Monk => {
                stats.str = 1;
                stats.agl = 1;
                stats.int = 1;
            }

            // enemies
            Goblin => {
                stats.agl = 1;
                stats.evs = 1;
            }
            Orc => {
                stats.str = 1;
                stats.sta = 1;
            }
            Hag => {
                stats.int = 1;
                stats.wis = 1;
            }
            Blackguard => {
                stats.str = 1;
                stats.agl = 1;
            }
            Demon => {
                stats.str = 1;
                stats.int = 1;
            }
            Drow => {
                stats.agl = 1;
                stats.int = 1;
            }
            Wrath => {
                stats.str = 1;
                stats.agl = 1;
                stats.int = 1;
            }
        }

        stats.set_level(random, level);
        stats
    }

    pub fn class(&self) -> CharacterClass {
        self.class
    }

    pub fn feats(&self) -> &CharacterFeats {
        &self.feats
    }

    pub fn feats_mut(&mut self) -> &mut CharacterFeats {
        &mut self.feats
    }

    pub fn level(&self) -> Level {
        self.level
    }

    pub fn max_hp(&self) -> u32 {
        const BASE_HP: u32 = 10;
        let mut hp = BASE_HP + BASE_HP * self.level().value();

        if self.sta > 0 {
            hp *= (self.sta + 1) as u32
        } else if self.sta < 0 {
            let sta_positive = (-self.sta) as u32;
            hp /= sta_positive + 1;
        }

        hp
    }

    pub fn get_damage(
        &self,
        attack_kind: AttackKind,
        random: &mut SimpleRand,
    ) -> (i32, DamageKind) {
        let weapon_damage = self.weapon_damage(random);
        let stats_damage = match attack_kind {
            AttackKind::Swing => self.str,
            AttackKind::Stab => self.agl,
            AttackKind::Spell => self.int,
        };

        let mut total = stats_damage + weapon_damage;

        let damage_kind = if self.lck > 0 {
            let roll = random.next_range(0, self.lck + 2).min(1);
            total *= roll;
            if roll > 1 {
                DamageKind::Critical
            } else {
                DamageKind::Regular
            }
        } else if self.lck < 0 {
            let positive = -self.lck;
            let roll = random.next_range(0, positive + 2).min(1);
            total /= roll;
            if roll > 1 {
                DamageKind::Unluck
            } else {
                DamageKind::Regular
            }
        } else {
            DamageKind::Regular
        };

        (total, damage_kind)
    }

    pub fn reduce_damage(&self, damage: Damage) -> i32 {
        let reduction = match damage.attack_kind() {
            AttackKind::Swing => self.str,
            AttackKind::Stab => self.agl,
            AttackKind::Spell => self.int,
        };
        const MINIMUM_DAMAGE: i32 = 1;
        (damage.amount() - reduction).max(MINIMUM_DAMAGE)
    }

    pub fn snapshot(&self) -> CharacterStatsSnapshot {
        CharacterStatsSnapshot {
            class: self.class,
            level: self.level,
            str: self.str,
            agl: self.agl,
            int: self.int,
            sta: self.sta,
            lck: self.lck,
            acc: self.acc,
            evs: self.evs,
            wis: self.wis,
            max_hp: self.max_hp(),
        }
    }

    pub fn set_level(&mut self, random: &mut SimpleRand, level: Level) {
        for current in (self.level.value() + 1)..(level.value() + 1) {
            // up a primary stat
            match self.class {
                Barbarian => {
                    self.str += 1;
                }
                Rogue => {
                    self.agl += 1;
                }
                Witch => {
                    self.int += 1;
                }
                Warrior => match random.toss_coin() {
                    true => self.str += 1,
                    false => self.agl += 1,
                },
                Priest => match random.toss_coin() {
                    true => self.str += 1,
                    false => self.int += 1,
                },
                Ranger => {
                    self.agl += 1;
                }
                Monk => match current % 3 {
                    0 => self.str += 1,
                    1 => self.agl += 1,
                    _ => self.int += 1,
                },

                // level up enemies
                Orc => {
                    self.str += 1;
                    self.sta += 1;
                }
                Goblin => {
                    self.agl += 1;
                    self.evs += 1;
                }
                Hag => {
                    self.int += 1;
                    self.wis += 1;
                }
                Blackguard => {
                    if current % 2 == 1 {
                        self.str += 1;
                    } else {
                        self.agl += 1;
                    }
                    self.sta += 1;
                }
                Demon => {
                    if current % 2 == 1 {
                        self.str += 1;
                    } else {
                        self.int += 1;
                    }
                    self.acc += 1;
                }
                Drow => {
                    self.agl += 1;
                    self.int += 1;
                }
                Wrath => {
                    match current % 3 {
                        0 => self.str += 1,
                        1 => self.agl += 1,
                        _ => self.int += 1,
                    }
                    self.evs += 1;
                }
            }

            if self.class.is_hero() {
                // up a random stat
                match random.next_range(0, 8) {
                    0 => self.str += 1,
                    1 => self.agl += 1,
                    2 => self.int += 1,
                    3 => self.sta += 1,
                    4 => self.lck += 1,
                    5 => self.acc += 1,
                    6 => self.evs += 1,
                    7 => self.wis += 1,
                    unexpected => {
                        println!("Unexpected {}", unexpected);
                    }
                }
            }
        }

        self.level = level;
    }

    pub fn change_attribute(&mut self, attribute: CharacterAttribute, value: i32) {
        match attribute {
            CharacterAttribute::STR => self.str += value,
            CharacterAttribute::AGL => self.agl += value,
            CharacterAttribute::INT => self.int += value,
            CharacterAttribute::STA => self.sta += value,
            CharacterAttribute::LCK => self.lck += value,
            CharacterAttribute::ACC => self.acc += value,
            CharacterAttribute::EVS => self.evs += value,
            CharacterAttribute::WIS => self.wis += value,
        }
    }

    pub fn get_attribute(&self, attribute: CharacterAttribute) -> i32 {
        match attribute {
            CharacterAttribute::STR => self.str,
            CharacterAttribute::AGL => self.agl,
            CharacterAttribute::INT => self.int,
            CharacterAttribute::STA => self.sta,
            CharacterAttribute::LCK => self.lck,
            CharacterAttribute::ACC => self.acc,
            CharacterAttribute::EVS => self.evs,
            CharacterAttribute::WIS => self.wis,
        }
    }

    fn weapon_damage(&self, random: &mut SimpleRand) -> i32 {
        if self.class.is_hero() {
            random.next_range(0, 2)
        } else {
            0
        }
    }
}
