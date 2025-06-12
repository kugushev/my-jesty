use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use crate::app::game::core::skills::hero_skill::{
    HeroSkill, HeroSkillAction, HeroSkillActionResult, HeroSkillActionResultEffect,
};
use crate::app::game::core::skills::skill_distance::SkillDistance::*;
use crate::app::game::core::skills::skill_effect_impact::SkillEffectImpact::*;
use crate::app::game::core::skills::skill_effect_impact::SkillEffectImpactAoeRadius::*;
use crate::app::game::core::skills::skill_effect_impact::SkillEffectImpactTarget;
use crate::app::game::core::skills::skill_effect_value::SkillEffectValue;
use crate::app::game::core::skills::skill_target::SkillTarget;
use alloc::vec;
use SkillEffectValue::*;
use SkillTarget::*;

pub fn magic_missile() -> HeroSkill {
    HeroSkill {
        name: "Magic Missile",
        description: "Create a missile from pure magic and...",
        target: Enemy,
        distance: Zone,
        actions: vec![
            HeroSkillAction {
                caption: "Throw to an enemy",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "The hero successfully hit the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption:
                        "The hero missed, but the missile has been exploded and damaged everyone in the area",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, HalfWidth)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The hero missed",
                    effects: vec![],
                },
            },
            HeroSkillAction {
                caption: "Launch a homing missile",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "The seeking missile found his target",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The seeking missile found his target, but exhaust damaged the hero",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The seeking missile found his target, but it is our ally",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }],
                },
            },
            HeroSkillAction {
                caption: "Trigger an unstable incantation",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "Inflicts the critical damage to the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Inflicts the small damage to the enemy and heal the others around",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Any, HalfWidth),
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The wild magic heals the enemy and inflicts medium damage to hero",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            }
        ],
    }
}
