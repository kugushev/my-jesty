use crate::app::common::map_spec::ZONE_HEIGHT;
use crate::app::game::core::character::MELEE_DISTANCE;
use core::fmt::{Display, Formatter};

#[derive(Copy, Clone)]
pub enum SkillDistance {
    Zero,
    Melee,
    HalfZone,
    Zone,
    TwoZones,
    AllZones,
}

impl SkillDistance {
    pub fn as_f32(&self) -> f32 {
        match self {
            SkillDistance::Zero => 0.0,
            SkillDistance::Melee => MELEE_DISTANCE * 2.0,
            SkillDistance::HalfZone => ZONE_HEIGHT / 2.0,
            SkillDistance::Zone => ZONE_HEIGHT,
            SkillDistance::TwoZones => ZONE_HEIGHT * 2.0,
            SkillDistance::AllZones => f32::MAX,
        }
    }
}

impl Display for SkillDistance {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            SkillDistance::Zero => write!(f, "0"),
            SkillDistance::Melee => write!(f, "Melee"),
            SkillDistance::HalfZone => write!(f, "Near"),
            SkillDistance::Zone => write!(f, "Medium"),
            SkillDistance::TwoZones => write!(f, "Far"),
            SkillDistance::AllZones => write!(f, "Everywhere"),
        }
    }
}
