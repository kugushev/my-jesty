use crate::app::game::common::attack::attack_kind::AttackKind;
use crate::app::game::common::attack::damage::Damage;
use crate::app::game::common::character::character_class::CharacterClass;
use crate::utils::SimpleRand;
use core::fmt::{Display, Formatter};
use serde::{Deserialize, Serialize};
use CharacterClass::*;

pub struct CharacterStats {
    class: CharacterClass,
    level: i32,
    str: i32,
    agl: i32,
    int: i32,
    sta: i32,
    lck: i32,
}

#[derive(Copy, Clone, Debug, Serialize, Deserialize)]
pub enum CharacterStatsEnum {
    STR,
    AGL,
    INT,
    STA,
    LCK,
}

impl Display for CharacterStatsEnum {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            CharacterStatsEnum::STR => write!(f, "STR"),
            CharacterStatsEnum::AGL => write!(f, "AGL"),
            CharacterStatsEnum::INT => write!(f, "INT"),
            CharacterStatsEnum::STA => write!(f, "STA"),
            CharacterStatsEnum::LCK => write!(f, "LCK"),
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct CharacterStatsSnapshot {
    pub class: CharacterClass,
    pub level: i32,
    pub str: i32,
    pub agl: i32,
    pub int: i32,
    pub sta: i32,
    pub lck: i32,
    pub max_hp: i32,
}

impl CharacterStats {
    pub(crate) fn new(class: CharacterClass) -> CharacterStats {
        let mut stats = CharacterStats {
            class,
            level: 1,
            str: 0,
            agl: 0,
            int: 0,
            sta: 0,
            lck: 0,
        };
        match class {
            Warrior => {
                stats.str = 1;
                stats.sta = 1;
            }
            Rogue => {
                stats.agl = 1;
                stats.lck = 1;
            }
            Mage => {
                stats.int = 2;
            }
            Militia => {
                stats.str = 1;
                stats.agl = 1;
            }

            // enemies
            Goblin => {
                stats.agl = 1;
                stats.lck = 5;
            }
            Orc => {
                stats.str = 3;
                stats.sta = 3;
            }
            DarkKnight => {
                stats.str = 10;
                stats.agl = 10;
                stats.sta = 10;
            }
        }

        stats
    }

    pub fn level(&self) -> i32 {
        self.level
    }

    pub fn max_hp(&self) -> i32 {
        const BASE_HP: i32 = 10;
        ((self.sta + 1) * BASE_HP).max(BASE_HP)
    }

    pub fn get_damage(&self, attack_kind: AttackKind, random: &mut SimpleRand) -> i32 {
        let weapon_damage = self.weapon_damage(random);
        let stats_damage = match attack_kind {
            AttackKind::Swing => self.str,
            AttackKind::Stab => self.agl,
            AttackKind::Spell => self.int,
        };

        let mut total = stats_damage + weapon_damage;

        let is_crit = random.next_range(0, 20) < self.lck;
        if is_crit {
            total *= 2;
        }

        total
    }

    pub fn reduce_damage(&self, damage: Damage) -> i32 {
        let reduction = match damage.kind() {
            AttackKind::Swing => self.str,
            AttackKind::Stab => self.agl,
            AttackKind::Spell => self.int,
        };
        (damage.amount() - reduction).max(0)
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
            max_hp: self.max_hp(),
        }
    }

    pub fn set_level(&mut self, random: &mut SimpleRand, level: i32) {
        for _ in self.level..(level + 1) {
            // up a primary stat
            match self.class {
                Rogue => {
                    self.agl += 1;
                }
                Warrior => {
                    self.str += 1;
                }
                Mage => {
                    self.int += 1;
                }
                Militia => match random.next_range(0, 2) {
                    0 => self.str += 1,
                    1 => self.agl += 1,
                    unexpected => {
                        println!("Unexpected {}", unexpected);
                    }
                },

                // no lvl up for enemies so far
                Orc | Goblin | DarkKnight => {}
            }

            // up a random stat
            match random.next_range(0, 5) {
                0 => self.str += 1,
                1 => self.agl += 1,
                2 => self.int += 1,
                3 => self.sta += 1,
                4 => self.lck += 1,
                unexpected => {
                    println!("Unexpected {}", unexpected);
                }
            }
        }

        self.level = level;
    }

    pub fn change_attribute(&mut self, attribute: CharacterStatsEnum, value: i32) {
        match attribute {
            CharacterStatsEnum::STR => self.str += value,
            CharacterStatsEnum::AGL => self.agl += value,
            CharacterStatsEnum::INT => self.int += value,
            CharacterStatsEnum::STA => self.sta += value,
            CharacterStatsEnum::LCK => self.lck += value,
        }
    }

    fn weapon_damage(&self, random: &mut SimpleRand) -> i32 {
        match self.class {
            Rogue | Warrior | Mage | Militia => random.next_range(0, 2),
            Orc | Goblin | DarkKnight => 0,
        }
    }
}

impl From<CharacterStatsSnapshot> for CharacterStats {
    fn from(stats: CharacterStatsSnapshot) -> CharacterStats {
        CharacterStats {
            class: stats.class,
            level: stats.level,
            str: stats.str,
            agl: stats.agl,
            int: stats.int,
            sta: stats.sta,
            lck: stats.lck,
        }
    }
}
