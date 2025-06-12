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

pub fn whirlwind() -> HeroSkill {
    HeroSkill {
        name: "Whirlwind",
        description: "Spin rapidly with your weapon, striking all nearby enemies",
        target: Enemy,
        distance: Melee,
        actions: vec![
            HeroSkillAction {
                caption: "Spinning strike",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Successfully strikes all nearby enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The spin is uncontrolled, hitting anyone nearby",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The spin makes you dizzy, causing self-damage",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Focused whirl",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Precisely strikes a single enemy multiple times",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Strikes the enemy but loses balance",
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
                    caption: "Misses the target and hits an ally instead",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }],
                },
            },
            HeroSkillAction {
                caption: "Tornado force",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "Creates a powerful whirlwind damaging all enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The tornado is wild and affects everyone",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Medium)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The tornado collapses, damaging you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Blade dance",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Performs a graceful blade dance hitting multiple enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The dance is clumsy, hitting enemies and allies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "Trips during the dance, injuring yourself",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Cyclone slash",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Creates a devastating cyclone of slashes",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The cyclone is unstable and affects everyone",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The cyclone backfires, critically damaging you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Lucky spin",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "The whirlwind finds and exploits enemy weaknesses",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The whirlwind damages enemies but also an ally",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The whirlwind dissipates with no effect",
                    effects: vec![],
                },
            },
        ],
    }
}