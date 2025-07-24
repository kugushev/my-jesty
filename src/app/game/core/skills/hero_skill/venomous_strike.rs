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

pub fn venomous_strike() -> HeroSkill {
    HeroSkill {
        name: "Venomous Strike",
        description: "Attack with poison-coated weapons that cause initial damage and continue to harm enemies over time.",
        target: Enemy,
        distance: Melee,
        actions: vec![
            // Action 1
            HeroSkillAction {
                caption: "Poisoned blade",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Strike with a poisoned blade, causing immediate and lingering damage",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage, // Initial strike
                            impact: First(SkillEffectImpactTarget::Enemy),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage, // Poison effect
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The blade grazes the enemy, applying some poison",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage, // Just the poison effect
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The poisoned blade cuts your own skin",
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
                caption: "Toxic dart",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Throw a toxic dart that delivers a concentrated dose of poison",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage, // Strong poison effect
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The dart hits but delivers only part of its poison",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The dart misses and breaks, releasing poison into the air",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Small),
                        },
                    ],
                },
            },
            // Action 3
            HeroSkillAction {
                caption: "Venom spray",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Spray venom in a wide arc, affecting multiple enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The venom spray is weaker but still hits multiple targets",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The venom blows back into your face",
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
                caption: "Envenomed weapon",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "Coat your weapon with a deadly toxin for a powerful strike",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The toxin is applied but is less potent than expected",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "You accidentally poison yourself while applying the toxin",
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
                caption: "Poison trap",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "Set a poison trap that catches the enemy by surprise",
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
                    caption: "The trap works but with less poison than intended",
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
                    caption: "The trap is triggered prematurely, affecting everyone nearby",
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
                caption: "Toxic infusion",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "Infuse your body with toxins, making your every attack poisonous",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The toxic infusion works but takes a toll on your body",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The toxins overwhelm your system, poisoning you severely",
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
