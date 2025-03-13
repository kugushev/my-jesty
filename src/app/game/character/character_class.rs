use crate::app::game::attack::attack_kind::AttackKind;
use crate::app::game::attack::attack_kind::AttackKind::{Spell, Stab, Swing};
use alloc::vec;
use alloc::vec::Vec;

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
