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

pub fn healing_touch() -> HeroSkill {
    HeroSkill {
        name: "Healing Touch",
        description: "Channel healing energy to mend wounds and restore health",
        target: Ally,
        distance: HalfZone,
        actions: vec![
            HeroSkillAction {
                caption: "Direct heal",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "Successfully heals the target's wounds",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Partially heals the target but drains your energy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Ally)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The healing energy dissipates with no effect",
                    effects: vec![],
                },
            },
            HeroSkillAction {
                caption: "Group heal",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "Heals all allies in the area",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Heals allies but also energizes nearby enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The healing energy backfires, damaging you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Self heal",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "Successfully heals your own wounds",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: SenderHimself,
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Partially heals yourself and a nearby ally",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: SenderHimself
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The healing energy harms instead of heals",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Targeted heal",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Precisely heals the most wounded ally",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Heals an ally but the energy is unstable",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Ally)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The healing energy misses and heals an enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
            },
            HeroSkillAction {
                caption: "Healing wave",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Sends a powerful wave of healing to all allies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Medium),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The wave is unstable and affects everyone",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Any, Medium)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The wave collapses, damaging you critically",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Lucky heal",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "The healing energy finds and mends critical wounds",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Medium),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Heals allies but drains your own health",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The healing energy fizzles out with no effect",
                    effects: vec![],
                },
            },
        ],
    }
}