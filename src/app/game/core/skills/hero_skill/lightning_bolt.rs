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

pub fn lightning_bolt() -> HeroSkill {
    HeroSkill {
        name: "Lightning Bolt",
        description: "Channel electricity and strike your enemies with lightning",
        target: Enemy,
        distance: TwoZones,
        actions: vec![
            HeroSkillAction {
                caption: "Direct strike",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "The lightning bolt strikes the enemy directly",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The lightning bolt partially hits the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The lightning bolt dissipates harmlessly",
                    effects: vec![],
                },
            },
            HeroSkillAction {
                caption: "Chain lightning",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "The lightning jumps between multiple enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The lightning jumps erratically, hitting anyone nearby",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The lightning backfires, shocking you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Thunderclap",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Creates a thunderous boom that damages all enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The thunderclap affects everyone in the area",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The thunderclap deafens you, causing damage",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Electrify",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Electrifies the enemy, causing significant damage",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Electrifies the enemy but also shocks yourself",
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
                    caption: "The electricity arcs to an ally instead",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }],
                },
            },
            HeroSkillAction {
                caption: "Storm call",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "Summons a lightning storm that strikes all enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The storm is wild and strikes randomly",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Medium)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The storm turns on you, causing critical damage",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Lucky strike",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "The lightning finds the enemy's weakness",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The lightning strikes the enemy but also an ally",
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
                    caption: "The lightning fizzles out with no effect",
                    effects: vec![],
                },
            },
        ],
    }
}