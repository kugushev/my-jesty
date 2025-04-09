use crate::app::game::core::character::character_stats::CharacterStatsSnapshot;
use core::fmt::{Display, Formatter};
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, Serialize, Deserialize)]
pub enum CharacterAttribute {
    STR,
    AGL,
    INT,
    STA,
    LCK,
}

impl Display for CharacterAttribute {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            CharacterAttribute::STR => write!(f, "STR"),
            CharacterAttribute::AGL => write!(f, "AGL"),
            CharacterAttribute::INT => write!(f, "INT"),
            CharacterAttribute::STA => write!(f, "STA"),
            CharacterAttribute::LCK => write!(f, "LCK"),
        }
    }
}

impl CharacterAttribute {
    pub fn get_value(&self, snapshot: CharacterStatsSnapshot) -> i32 {
        match self {
            CharacterAttribute::STR => snapshot.str,
            CharacterAttribute::AGL => snapshot.agl,
            CharacterAttribute::INT => snapshot.int,
            CharacterAttribute::STA => snapshot.sta,
            CharacterAttribute::LCK => snapshot.lck,
        }
    }
}
