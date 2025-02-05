use alloc::boxed::Box;
use crate::app::game::character::character_animations::CharacterAttackKind;
use alloc::vec;
use alloc::vec::Vec;
use CharacterAttackKind::Spell;
use CharacterAttackKind::Stab;
use CharacterAttackKind::Swing;

#[derive(Copy, Clone, Debug)]
pub enum CharacterClass {
    Rogue,
    Warrior,

    // enemies
    Orc,
}

impl CharacterClass {
    pub fn attacks(&self) -> Vec<CharacterAttackKind> {
        match self {
            CharacterClass::Rogue => vec![Stab],
            CharacterClass::Warrior => vec![Stab, Swing],
            CharacterClass::Orc => vec![Swing],
        }
    }
}
