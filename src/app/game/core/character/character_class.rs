use crate::app::game::core::attack::attack_kind::AttackKind;
use crate::app::game::core::attack::attack_kind::AttackKind::{Spell, Stab, Swing};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Display;
use CharacterClass::*;

#[derive(Copy, Clone, Debug)]
pub enum CharacterClass {
    // heroes
    Barbarian,
    Rogue,
    Witch,
    Warrior,
    Priest,
    Ranger,
    Monk,

    // enemies
    Orc,
    Goblin,
    Hag,
    Blackguard,
    Demon,
    Drow,
    Wrath,
}

impl CharacterClass {
    pub fn attacks(&self) -> Vec<AttackKind> {
        match self {
            // heroes
            Barbarian => vec![Swing],
            Rogue => vec![Stab],
            Witch => vec![Spell],
            Warrior => vec![Stab, Swing],
            Priest => vec![Swing, Spell],
            Ranger => vec![Stab, Spell],
            Monk => vec![Stab, Swing, Spell],
            // enemies
            Orc => vec![Swing],
            Goblin => vec![Stab],
            Hag => vec![Spell],
            Blackguard => vec![Stab, Swing],
            Demon => vec![Swing, Spell],
            Drow => vec![Stab, Spell],
            Wrath => vec![Stab, Swing, Spell],
        }
    }

    pub fn is_hero(&self) -> bool {
        match self {
            Barbarian | Rogue | Witch | Warrior | Priest | Ranger | Monk => true,
            Orc | Goblin | Hag | Blackguard | Demon | Drow | Wrath => false,
        }
    }
}

impl Display for CharacterClass {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                // heroes
                Barbarian => "Barbarian",
                Rogue => "Rogue",
                Witch => "Witch",
                Warrior => "Warrior",
                Priest => "Priest",
                Ranger => "Ranger",
                Monk => "Monk",
                // enemies
                Orc => "Orc",
                Goblin => "Goblin",
                Hag => "Hag",
                Blackguard => "Dark Knight",
                Demon => "Demon",
                Drow => "Drow",
                Wrath => "Wrath",
            }
        )
    }
}
