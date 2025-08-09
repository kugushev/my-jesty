use crate::app::game::core::character::character_stats::CharacterStatsSnapshot;
use crate::utils::SimpleRand;
use core::fmt::{Display, Formatter};

#[derive(Copy, Clone, Debug)]
pub enum CharacterAttribute {
    STR,
    AGL,
    INT,
    STA,
    LCK,
    ACC,
    EVS,
    WIS
}

impl Display for CharacterAttribute {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            CharacterAttribute::STR => write!(f, "STR"),
            CharacterAttribute::AGL => write!(f, "AGL"),
            CharacterAttribute::INT => write!(f, "INT"),
            CharacterAttribute::STA => write!(f, "STA"),
            CharacterAttribute::LCK => write!(f, "LCK"),
            CharacterAttribute::ACC => write!(f, "ACC"),
            CharacterAttribute::EVS => write!(f, "EVS"),
            CharacterAttribute::WIS => write!(f, "WIS"),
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
            CharacterAttribute::ACC => snapshot.acc,
            CharacterAttribute::EVS => snapshot.evs,
            CharacterAttribute::WIS => snapshot.wis
        }
    }

    pub fn roll(self, snapshot: CharacterStatsSnapshot, rand: &mut SimpleRand) -> i32 {
        let mut result = 0;
        let rolls = self.get_value(snapshot);
        let is_negative = rolls < 0;

        for _ in 0..rolls.abs() {
            let roll = rand.toss_coin();
            println!("Roll {}: {} is_negative={is_negative}", self, roll);
            let roll_value = if roll { 1 } else { 0 };
            if is_negative {
                result -= roll_value;
            } else {
                result += roll_value;
            }
        }

        result
    }
}
