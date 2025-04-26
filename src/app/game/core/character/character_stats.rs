use crate::app::game::core::attack::attack_kind::AttackKind;
use crate::app::game::core::attack::damage::Damage;
use crate::app::game::core::character::character_attribute::CharacterAttribute;
use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::core::level::Level;
use crate::utils::SimpleRand;
use CharacterClass::*;

pub struct CharacterStats {
    class: CharacterClass,
    level: Level,
    str: i32,
    agl: i32,
    int: i32,
    sta: i32,
    lck: i32,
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
    pub max_hp: i32,
}

impl CharacterStats {
    pub(crate) fn new(
        class: CharacterClass,
        random: &mut SimpleRand,
        level: Level,
    ) -> CharacterStats {
        let mut stats = CharacterStats {
            class,
            level: Level::first(),
            str: 0,
            agl: 0,
            int: 0,
            sta: 0,
            lck: 0,
        };
        match class {
            Warrior => {
                stats.str = 1;
                stats.agl = 1;
            }
            Rogue => {
                stats.agl = 1;
                stats.lck = 1;
            }
            Mage => {
                stats.int = 2;
            }
            Militia => {
                stats.agl = 1;
                stats.sta = 1;
            }

            // enemies
            Goblin => {
                stats.agl = 2;
            }
            Orc => {
                stats.str = 2;
            }
            DarkKnight => {
                stats.str = 1;
                stats.agl = 1;
            }
        }

        stats.set_level(random, level);
        stats
    }

    pub fn level(&self) -> Level {
        self.level
    }

    pub fn max_hp(&self) -> i32 {
        const BASE_HP: i32 = 10;
        const STA_HP: i32 = 20;
        (BASE_HP + self.sta * STA_HP).max(BASE_HP)
    }

    pub fn get_damage(&self, attack_kind: AttackKind, random: &mut SimpleRand) -> i32 {
        let weapon_damage = self.weapon_damage(random);
        let stats_damage = match attack_kind {
            AttackKind::Swing => self.str,
            AttackKind::Stab => self.agl,
            AttackKind::Spell => self.int,
        };

        let mut total = stats_damage + weapon_damage;

        let roll = random.next_range(0, 5);
        let crit = (1 + self.lck - roll).max(1);
        total *= crit;
        if crit > 1 {
            println!("Crit: {}. Damage: {}", crit, total);
        }

        total
    }

    pub fn reduce_damage(&self, damage: Damage) -> i32 {
        let reduction = match damage.kind() {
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
            max_hp: self.max_hp(),
        }
    }

    pub fn set_level(&mut self, random: &mut SimpleRand, level: Level) {
        for current in (self.level.value() + 1)..(level.value() + 1) {
            // up a primary stat
            match self.class {
                Rogue => {
                    self.agl += 1;
                }
                Warrior => match random.next_range(0, 2) {
                    0 => self.str += 1,
                    1 => self.agl += 1,
                    unexpected => {
                        println!("Unexpected {}", unexpected);
                    }
                },
                Mage => {
                    self.int += 1;
                }
                Militia => {
                    self.agl += 1;
                }

                // level up enemies
                Orc => {
                    self.str += 1;
                    self.sta += 1;
                }
                Goblin => {
                    self.agl += 1;
                    self.lck += 1;
                }
                DarkKnight => {
                    if current % 2 == 1 {
                        self.str += 1;
                    } else {
                        self.agl += 1;
                    }
                    self.sta += 1;
                }
            }

            if self.class.is_hero() {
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
