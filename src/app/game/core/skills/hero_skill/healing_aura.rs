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

pub fn healing_aura() -> HeroSkill {
    HeroSkill {
        name: "Healing Aura",
        description: "Create a healing aura around allies that restores health and provides various beneficial effects.",
        target: Ally,
        distance: Zone,
        actions: vec![
            // Action 1
            HeroSkillAction {
                caption: "Gentle glow",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "A soft healing light surrounds allies, restoring health",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The healing light flickers, providing minimal healing",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Ally)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The healing energy dissipates without effect",
                    effects: vec![],
                },
            },
            // Action 2
            HeroSkillAction {
                caption: "Focused healing",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "Channel intense healing energy into a single ally",
                    effects: vec![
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
                    caption: "The focused healing is less effective than intended",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Ally)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The healing energy rebounds, draining your own vitality",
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
                caption: "Rejuvenating pulse",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "A powerful pulse of healing energy washes over all allies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Medium),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The healing pulse is weaker but still helps allies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The pulse drains your energy without healing others",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: SenderHimself,
                        },
                    ],
                },
            },
            // Action 4
            HeroSkillAction {
                caption: "Life transfer",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "Channel your own life force to heal allies significantly",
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
                    caption: "Transfer life force but at great cost to yourself",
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
                    caption: "The life transfer backfires, draining your vitality",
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
                caption: "Blessed circle",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "Create a blessed circle that continuously heals allies within it",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Ally, Small),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: SenderHimself,
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The blessed circle forms but with unpredictable healing",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(SkillEffectImpactTarget::Any, Small)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The blessing inverts, creating a harmful circle",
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
                caption: "Divine intervention",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "Call upon divine power to heal a critically wounded ally",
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
                    caption: "The divine power is weaker but still provides healing",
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
                    caption: "The divine power is misdirected, healing an enemy instead",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        },
                    ],
                },
            },
        ],
    }
}