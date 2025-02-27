use crate::app::game::attack::attack_kind::AttackKind;
use crate::app::game::attack::attack_kind::AttackKind::{Stab, Swing};
use alloc::vec;
use alloc::vec::Vec;

#[derive(Copy, Clone, Debug)]
pub enum CharacterClass {
    Rogue,
    Warrior,

    // enemies
    Orc,
}

impl CharacterClass {
    pub fn attacks(&self) -> Vec<AttackKind> {
        match self {
            CharacterClass::Rogue => vec![Stab],
            CharacterClass::Warrior => vec![Stab, Swing],
            CharacterClass::Orc => vec![Swing],
        }
    }
}
