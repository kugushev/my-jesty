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

pub fn fireball() -> HeroSkill {
    HeroSkill {
        name: "Fireball",
        description: "Conjure a ball of fire and launch it at your enemies",
        target: Enemy,
        distance: Zone,
        actions: vec![
            HeroSkillAction {
                caption: "Direct hit",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "The fireball hits the enemy directly",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The fireball grazes the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The fireball misses completely",
                    effects: vec![],
                },
            },
            HeroSkillAction {
                caption: "Explosive blast",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "The fireball explodes with maximum force",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The explosion damages enemies but also allies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The fireball explodes prematurely, damaging the caster",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Wall of flame",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "Creates a wall of flame that damages all enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The wall is unstable and damages random targets",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The wall collapses, damaging the caster",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Homing flames",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "The flames seek out and damage the strongest enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The flames damage an enemy but burn the caster",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The flames go wild and damage an ally",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }],
                },
            },
            HeroSkillAction {
                caption: "Fire nova",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "Releases a powerful nova of fire in all directions",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The nova is unstable and damages everyone",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Medium)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The nova implodes, critically damaging the caster",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Lucky shot",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "The fireball hits an enemy's weak spot",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The fireball damages the enemy but also an ally",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The fireball fizzles out with no effect",
                    effects: vec![],
                },
            },
        ],
    }
}