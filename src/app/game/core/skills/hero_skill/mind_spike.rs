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

pub fn mind_spike() -> HeroSkill {
    HeroSkill {
        name: "Mind Spike",
        description: "A mental attack that bypasses physical defenses, directly targeting the enemy's psyche.",
        target: Enemy,
        distance: Zone,
        actions: vec![
            // Action 1
            HeroSkillAction {
                caption: "Mental jab",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "A quick mental jab that causes sharp pain in the enemy's mind",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The mental jab is weaker but still causes discomfort",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The mental connection backfires, causing a headache",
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
                caption: "Psychic assault",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "Launch a full psychic assault on the enemy's mind",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The psychic assault is partially resisted",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The psychic assault is reflected back at you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            },
            // Action 3
            HeroSkillAction {
                caption: "Mind blast",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "Release a powerful blast of psychic energy affecting multiple minds",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The mind blast is weaker but still affects multiple targets",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "Lose control of the mind blast, affecting everyone nearby",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small),
                        },
                    ],
                },
            },
            // Action 4
            HeroSkillAction {
                caption: "Memory drain",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "Extract memories from the enemy's mind, causing confusion and pain",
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
                            value: SmallHeal, // Representing gaining knowledge
                            impact: SenderHimself,
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Extract some memories but the process is mentally taxing",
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
                    caption: "The memory extraction fails, overwhelming your mind with chaos",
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
                caption: "Psychic link",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Establish a psychic link to transfer pain from yourself to the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal, // Representing pain transfer away from self
                            impact: SenderHimself,
                        },
                        HeroSkillActionResultEffect {
                            value: MediumDamage, // Pain transferred to enemy
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The psychic link is unstable, transferring pain in both directions",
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
                    caption: "The psychic link reverses, transferring pain from the enemy to you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            },
            // Action 6
            HeroSkillAction {
                caption: "Nightmare vision",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Project terrifying visions into the enemy's mind",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The nightmare visions affect the enemy but also haunt you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The nightmare visions consume your own mind instead",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            },
        ],
    }
}