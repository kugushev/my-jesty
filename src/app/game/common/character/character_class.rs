use crate::app::game::common::attack::attack_kind::AttackKind;
use crate::app::game::common::attack::attack_kind::AttackKind::{Spell, Stab, Swing};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Display;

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
            CharacterClass::Rogue => vec![Stab],
            CharacterClass::Warrior => vec![Stab, Swing],
            CharacterClass::Mage => vec![Spell],
            CharacterClass::Militia => vec![Stab],

            // enemies
            CharacterClass::Orc => vec![Swing],
            CharacterClass::Goblin => vec![Stab],
            CharacterClass::DarkKnight => vec![Stab, Swing],
        }
    }
}

impl Display for CharacterClass {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                CharacterClass::Rogue => "Rogue",
                CharacterClass::Warrior => "Warrior",
                CharacterClass::Mage => "Mage",
                CharacterClass::Militia => "Militia",
                CharacterClass::Orc => "Orc",
                CharacterClass::Goblin => "Goblin",
                CharacterClass::DarkKnight => "Dark Knight",
            }
        )
    }
}
