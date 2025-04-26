use crate::app::game::core::attack::attack_kind::AttackKind;
use crate::app::game::core::attack::attack_kind::AttackKind::{Spell, Stab, Swing};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Display;
use CharacterClass::*;

#[derive(Copy, Clone, Debug)]
pub enum CharacterClass {
    Rogue,
    Warrior,
    Mage,
    Militia,

    // enemies
    Orc,
    Goblin,
    DarkKnight,
}

impl CharacterClass {
    pub fn attacks(&self) -> Vec<AttackKind> {
        match self {
            Rogue => vec![Stab],
            Warrior => vec![Stab, Swing],
            Mage => vec![Spell],
            Militia => vec![Stab],

            // enemies
            Orc => vec![Swing],
            Goblin => vec![Stab],
            DarkKnight => vec![Stab, Swing],
        }
    }

    pub fn is_hero(&self) -> bool {
        match self {
            Rogue | Warrior | Mage | Militia => true,
            Orc | Goblin | DarkKnight => false,
        }
    }
}

impl Display for CharacterClass {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Rogue => "Rogue",
                Warrior => "Warrior",
                Mage => "Mage",
                Militia => "Militia",
                Orc => "Orc",
                Goblin => "Goblin",
                DarkKnight => "Dark Knight",
            }
        )
    }
}
