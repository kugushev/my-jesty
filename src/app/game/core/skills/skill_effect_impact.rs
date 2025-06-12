use crate::app::common::v_screen::SCREEN_WIDTH;
use core::fmt::{Display, Formatter};

#[derive(Copy, Clone)]
pub enum SkillEffectImpact {
    SenderHimself,
    First(SkillEffectImpactTarget),
    AOE(SkillEffectImpactTarget, SkillEffectImpactAoeRadius),
}

impl Display for SkillEffectImpact {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            SkillEffectImpact::SenderHimself => write!(f, "Hero himself/herself"),
            SkillEffectImpact::First(target) => match target {
                SkillEffectImpactTarget::Enemy => write!(f, "An Enemy"),
                SkillEffectImpactTarget::Ally => write!(f, "An Ally"),
                SkillEffectImpactTarget::Any => write!(f, "Any"),
            },
            SkillEffectImpact::AOE(target, radius) => match target {
                SkillEffectImpactTarget::Enemy => write!(f, "All Enemies in the {radius:?} radius"),
                SkillEffectImpactTarget::Ally => write!(f, "All Allies in the {radius:?} radius"),
                SkillEffectImpactTarget::Any => write!(f, "Anyone in the {radius:?} radius"),
            },
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub enum SkillEffectImpactTarget {
    Enemy,
    Ally,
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
