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

pub fn thunderous_smash() -> HeroSkill {
    HeroSkill {
        name: "Thunder Smash",
        description: "Slam the ground with tremendous force, creating shockwaves that damage and stagger enemies.",
        target: Point,
        distance: Melee,
        actions: vec![
            // Action 1
            HeroSkillAction {
                caption: "Ground pound",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Smash the ground with incredible force, creating a powerful shockwave",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The ground pound creates a smaller shockwave",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The impact jars your arms, causing pain",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            },
            // Action 2
            HeroSkillAction {
                caption: "Seismic slam",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Create a localized earthquake that damages all nearby enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The earthquake is less powerful but still effective",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "Lose balance during the slam and fall to the ground",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            },
            // Action 3
            HeroSkillAction {
                caption: "Focused impact",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Target a specific point for maximum damage to a single enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The impact is slightly off-target but still powerful",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "Miss completely and strike the ground hard, hurting yourself",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            },
            // Action 4
            HeroSkillAction {
                caption: "Thunder clap",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "Clap with such force that it creates a thunderous shockwave",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The thunder clap is powerful but strains your muscles",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The thunder clap backfires, deafening and disorienting you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            },
            // Action 5
            HeroSkillAction {
                caption: "Shockwave chain",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "Create a series of shockwaves that bounce between enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The shockwaves hit fewer targets than intended",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The shockwaves bounce wildly, hitting random targets",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small),
                        },
                    ],
                },
            },
            // Action 6
            HeroSkillAction {
                caption: "Earthshaker",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "Unleash a devastating ground slam that creates multiple shockwaves",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Big),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The earthshaker is powerful but difficult to control",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Medium),
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "Lose control of the earthshaker, causing chaos everywhere",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Big),
                        },
                    ],
                },
            },
        ],
    }
}