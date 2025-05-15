use crate::app::event::action::Action;
use crate::app::game::core::character::character_attribute::CharacterAttribute;
use crate::app::game::core::skills::skill_effect::SkillEffect;
use crate::app::game::core::skills::skill_target::SkillTarget;
use alloc::vec::Vec;
use crate::app::game::core::skills::skill_distance::SkillDistance;
use crate::app::game::core::skills::skill_radius::SkillRadius;

pub mod magic_missile;

pub struct HeroSkill {
    pub name: &'static str,
    pub description: &'static str,
    pub actions: Vec<HeroSkillAction>,
}

pub struct HeroSkillAction {
    pub caption: &'static str,
    pub distance: SkillDistance,
    pub attribute_check: Vec<CharacterAttribute>,
    pub success: HeroSkillActionResult,
    pub partial_success: HeroSkillActionResult,
    pub failure: HeroSkillActionResult,
}

pub struct HeroSkillActionResult {
    pub caption: &'static str,
    pub effects: Vec<HeroSkillActionResultEffect>,
}

pub struct HeroSkillActionResultEffect {
    pub effect: SkillEffect,
    pub target: SkillTarget,
    pub radius: SkillRadius,
}
