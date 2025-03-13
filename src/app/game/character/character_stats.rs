use crate::app::game::attack::attack_kind::AttackKind;
use crate::app::game::attack::damage::Damage;
use crate::app::game::character::character_class::CharacterClass;
use crate::utils::SimpleRand;

pub struct CharacterStats {
    class: CharacterClass,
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
            class,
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
            str: self.str,
            agl: self.agl,
            int: self.int,
            sta: self.sta,
            lck: self.lck,
            max_hp: self.max_hp(),
        }
    }

    fn weapon_damage(&self, random: &mut SimpleRand) -> i32 {
        match self.class {
            CharacterClass::Rogue
            | CharacterClass::Warrior
            | CharacterClass::Mage
            | CharacterClass::Militia => random.next_range(0, 2),
            CharacterClass::Orc | CharacterClass::Goblin | CharacterClass::DarkKnight => 0,
        }
    }
}
