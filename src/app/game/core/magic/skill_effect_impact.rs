use crate::app::common::v_screen::SCREEN_WIDTH;
use core::fmt::{Display, Formatter};

#[derive(Copy, Clone)]
pub enum SkillEffectImpact {
    First(SkillEffectImpactTarget),
    Random(SkillEffectImpactTarget, SkillEffectImpactAoeRadius),
    AOE(SkillEffectImpactTarget, SkillEffectImpactAoeRadius),
}

impl Display for SkillEffectImpact {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            SkillEffectImpact::First(target) => match target {
                SkillEffectImpactTarget::Enemy => write!(f, "An Enemy"),
                SkillEffectImpactTarget::Hero => write!(f, "A Hero"),
                SkillEffectImpactTarget::Any => write!(f, "Any"),
            },
            SkillEffectImpact::Random(target, radius) => match target {
                SkillEffectImpactTarget::Enemy => {
                    write!(f, "A Random Enemy in the {radius:?} radius")
                }
                SkillEffectImpactTarget::Hero => {
                    write!(f, "A Random Hero in the {radius:?} radius")
                }
                SkillEffectImpactTarget::Any => write!(f, "A Random in the {radius:?} radius"),
            },
            SkillEffectImpact::AOE(target, radius) => match target {
                SkillEffectImpactTarget::Enemy => write!(f, "All Enemies in the {radius:?} radius"),
                SkillEffectImpactTarget::Hero => write!(f, "All Heroes in the {radius:?} radius"),
                SkillEffectImpactTarget::Any => write!(f, "Anyone in the {radius:?} radius"),
            },
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub enum SkillEffectImpactTarget {
    Enemy,
    Hero,
    Any,
}

#[derive(Copy, Clone, Debug)]
pub enum SkillEffectImpactAoeRadius {
    Small,
    Medium,
    Big,
}

impl SkillEffectImpactAoeRadius {
    pub fn distance(&self) -> f32 {
        match self {
            SkillEffectImpactAoeRadius::Small => SCREEN_WIDTH / 2.0,
            SkillEffectImpactAoeRadius::Medium => SCREEN_WIDTH,
            SkillEffectImpactAoeRadius::Big => SCREEN_WIDTH * 2.0,
        }
    }
}
