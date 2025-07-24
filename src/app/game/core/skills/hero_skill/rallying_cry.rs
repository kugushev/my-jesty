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

pub fn rallying_cry() -> HeroSkill {
    HeroSkill {
        name: "Rallying Cry",
        description: "Boost allies' morale and strength with an inspiring battle cry that reinvigorates their spirit.",
        target: Ally,
        distance: Zone,
        actions: vec![
            // Action 1
            HeroSkillAction {
                caption: "Battle shout",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "A powerful shout fills allies with courage and strength",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal, // Representing morale boost
                            impact: AOE(SkillEffectImpactTarget::Ally, Medium),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The shout is less powerful but still inspires nearby allies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The shout comes out as a squeak, embarrassing yourself",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage, // Representing morale loss
                            impact: SenderHimself,
                        },
                    ],
                },
            },
            // Action 2
            HeroSkillAction {
                caption: "Inspiring speech",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "Your words inspire allies to fight with renewed vigor",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Your speech is somewhat inspiring but drains your energy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "Your speech falls flat, lowering everyone's morale",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small),
                        },
                    ],
                },
            },
            // Action 3
            HeroSkillAction {
                caption: "War chant",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "Lead allies in a rhythmic war chant that builds their courage",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Medium),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: SenderHimself,
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The war chant is effective but exhausts you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Medium)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "You lose the rhythm, creating confusion among allies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small),
                        },
                    ],
                },
            },
            // Action 4
            HeroSkillAction {
                caption: "Personal challenge",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Challenge a specific ally to greatness, significantly boosting them",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Ally),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Ally),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Ally),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The challenge is accepted but with less enthusiasm",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Ally)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Ally)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The ally takes offense at your challenge, lowering their morale",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Ally),
                        },
                    ],
                },
            },
            // Action 5
            HeroSkillAction {
                caption: "Intimidate foes",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Intimidate enemies while boosting allies' confidence",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Your intimidation is less effective than intended",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "Your attempt at intimidation makes you look foolish",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            },
            // Action 6
            HeroSkillAction {
                caption: "Heroic presence",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "Your heroic presence inspires all allies to greatness",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Big),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: SenderHimself,
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "Your presence inspires some but not all allies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: SenderHimself,
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "Your attempt at heroism falls flat, embarrassing everyone",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            },
        ],
    }
}