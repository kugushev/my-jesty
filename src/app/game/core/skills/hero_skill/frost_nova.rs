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

pub fn frost_nova() -> HeroSkill {
    HeroSkill {
        name: "Frost Nova",
        description: "Release a burst of freezing energy that damages and immobilizes enemies caught in its radius.",
        target: Point,
        distance: Zone,
        actions: vec![
            // Action 1
            HeroSkillAction {
                caption: "Freezing burst",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "A burst of freezing energy immobilizes enemies in the area",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage, // Cold damage + immobilization
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The freezing burst is weaker, only slowing enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The frost backfires, freezing your hands",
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
                caption: "Ice prison",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "Create a solid ice prison around a single enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage, // Representing complete immobilization + damage
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The ice prison forms but is not completely solid",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The ice forms around you instead of the target",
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
                caption: "Frost shards",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Launch multiple sharp ice shards at nearby enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Some ice shards hit their targets",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The ice shards shatter and fly in all directions",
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
                caption: "Glacial armor",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "Form a protective layer of ice around yourself and allies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal, // Representing protection
                            impact: AOE(SkillEffectImpactTarget::Ally, Small),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: SenderHimself,
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The ice armor forms but is thinner than intended",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: SenderHimself
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The ice forms too rigidly, restricting movement",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            },
            // Action 5
            HeroSkillAction {
                caption: "Blizzard",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Summon a localized blizzard that damages all enemies in a large area",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Big),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The blizzard forms but is less intense than intended",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "Lose control of the blizzard, affecting everyone in the area",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Any, Medium),
                        },
                    ],
                },
            },
            // Action 6
            HeroSkillAction {
                caption: "Frozen ground",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "Freeze the ground, causing enemies to slip and fall",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The ground becomes slippery but not completely frozen",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Medium)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "You slip on your own ice and fall",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            },
        ],
    }
}