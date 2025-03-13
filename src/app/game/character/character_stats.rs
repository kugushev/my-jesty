use crate::app::game::character::character_class::CharacterClass;

pub struct CharacterStats {
    str: i32,
    agl: i32,
    int: i32,
    sta: i32,
    lck: i32,
}

#[derive(Copy, Clone, Debug)]
pub struct CharacterStatsSnapshot {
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
            str: 0,
            agl: 0,
            int: 0,
            sta: 0,
            lck: 0,
        };
        match class {
            CharacterClass::Warrior => {
                stats.str = 1;
                stats.sta = 1;
            }
            CharacterClass::Rogue => {
                stats.agl = 1;
                stats.lck = 1;
            }
            CharacterClass::Mage => {
                stats.int = 2;
            }
            CharacterClass::Militia => {
                stats.str = 1;
                stats.agl = 1;
            }

            // enemies
            CharacterClass::Orc => stats.str = 2,
            CharacterClass::Goblin => stats.agl = 1,
            CharacterClass::DarkKnight => {
                stats.str = 2;
                stats.agl = 2;
            }
        }

        stats
    }

    pub fn max_hp(&self) -> i32 {
        const BASE_HP: i32 = 10;
        ((self.sta + 1) * BASE_HP).max(BASE_HP)
    }

    pub fn snapshot(&self) -> CharacterStatsSnapshot {
        CharacterStatsSnapshot {
            str: self.str,
            agl: self.agl,
            int: self.int,
            sta: self.sta,
            lck: self.lck,
            max_hp: self.max_hp()
        }
    }
}
