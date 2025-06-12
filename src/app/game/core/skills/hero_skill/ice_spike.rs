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

pub fn ice_spike() -> HeroSkill {
    HeroSkill {
        name: "Ice Spike",
        description: "Form a sharp spike of ice and launch it at your foes",
        target: Enemy,
        distance: Zone,
        actions: vec![
            HeroSkillAction {
                caption: "Piercing shot",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "The ice spike pierces through the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The ice spike grazes the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The ice spike shatters before reaching the target",
                    effects: vec![],
                },
            },
            HeroSkillAction {
                caption: "Freezing blast",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "The ice spike explodes, freezing all enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The ice spike explodes, affecting everyone nearby",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The ice spike explodes in your hands, freezing you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Ice wall",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "Creates a wall of ice that damages enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The ice wall is unstable and affects random targets",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The ice wall collapses on you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Frost shards",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Launches multiple ice shards at the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The shards scatter, hitting an enemy and yourself",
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
                    caption: "The shards fly wildly and hit an ally",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }],
                },
            },
            HeroSkillAction {
                caption: "Freezing aura",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "Creates a freezing aura that damages all enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The aura is unstable and affects everyone",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Medium)
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The aura backfires and freezes you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: SenderHimself,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Lucky freeze",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "The ice spike hits an enemy's vital spot",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The ice spike damages the enemy but also an ally",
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
                    caption: "The ice spike melts before reaching the target",
                    effects: vec![],
                },
            },
        ],
    }
}