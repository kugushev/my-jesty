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

pub fn shadow_strike() -> HeroSkill {
    HeroSkill {
        name: "Shadow Strike",
        description: "Harness the power of shadows to strike your enemies",
        target: Enemy,
        distance: Melee,
        actions: vec![
            HeroSkillAction {
                caption: "Backstab",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Successfully strikes the enemy from behind",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Grazes the enemy with your shadow blade",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The shadow dissipates before striking",
                    effects: vec![],
                },
            },
            HeroSkillAction {
                caption: "Shadow veil",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "Creates a veil of shadows that damages all enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The shadow veil is unstable and affects everyone",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The shadows turn on you, causing damage",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Shadow step",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Steps through shadows to strike an enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The shadow step is disorienting, affecting your aim",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "Gets lost in the shadows, emerging near an ally",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }],
                },
            },
            HeroSkillAction {
                caption: "Umbral blade",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Forms a blade of pure shadow that cuts deeply",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The umbral blade is unstable, affecting you too",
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
                    caption: "The umbral blade shatters, damaging you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Shadow nova",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "Releases a nova of shadow energy damaging all enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The shadow nova is wild and affects everyone",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Medium)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The shadow nova implodes, critically damaging you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Lucky shadow",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "The shadow finds and exploits the enemy's weakness",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The shadow strikes the enemy but also an ally",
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
                    caption: "The shadow dissipates with no effect",
                    effects: vec![],
                },
            },
        ],
    }
}