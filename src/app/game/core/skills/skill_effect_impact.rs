use crate::app::common::v_screen::SCREEN_WIDTH;

#[derive(Copy, Clone)]
pub enum SkillEffectImpact {
    SenderHimself,
    First(SkillEffectImpactTarget),
    AOE(SkillEffectImpactTarget, SkillEffectImpactAoeRadius),
}

#[derive(Copy, Clone)]
pub enum SkillEffectImpactTarget {
    Enemy,
    Ally,
    Any,
}

#[derive(Copy, Clone)]
pub enum SkillEffectImpactAoeRadius {
    HalfWidth,
    Width,
}

impl SkillEffectImpactAoeRadius {
    pub fn distance(&self) -> f32 {
        match self {
            SkillEffectImpactAoeRadius::HalfWidth => SCREEN_WIDTH / 2.0,
            SkillEffectImpactAoeRadius::Width => SCREEN_WIDTH,
        }
    }
}
