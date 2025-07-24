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

pub fn arcane_blast() -> HeroSkill {
    HeroSkill {
        name: "Arcane Blast",
        description: "Unleash a blast of arcane energy that damages enemies and can have various magical effects.",
        target: Enemy,
        distance: Zone,
        actions: vec![
            // Action 1
            HeroSkillAction {
                caption: "Focus blast",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "A concentrated blast of arcane energy strikes the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The blast hits but with reduced power",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The arcane energy dissipates harmlessly",
                    effects: vec![],
                },
            },
            // Action 2
            HeroSkillAction {
                caption: "Explosive blast",
                attribute_check: INT,
                success: HeroSkillActionResult {
                    caption: "The arcane blast explodes, damaging multiple enemies",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The blast explodes but with reduced power and range",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: AOE(SkillEffectImpactTarget::Enemy, Small)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The blast fizzles and explodes near the caster",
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
                caption: "Quick blast",
                attribute_check: AGL,
                success: HeroSkillActionResult {
                    caption: "A rapid blast catches the enemy off guard",
                    effects: vec![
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
                    caption: "The quick blast lands but with less precision",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy)
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The hasty casting causes the blast to miss entirely",
                    effects: vec![],
                },
            },
            // Action 4
            HeroSkillAction {
                caption: "Charged blast",
                attribute_check: STA,
                success: HeroSkillActionResult {
                    caption: "A fully charged blast deals massive damage",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The charged blast hits but drains the caster",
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
                    caption: "The charged energy backfires on the caster",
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
                caption: "Arcane barrage",
                attribute_check: LCK,
                success: HeroSkillActionResult {
                    caption: "Multiple arcane blasts strike the enemy",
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
                    caption: "Some blasts hit while others go astray",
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
                    caption: "The barrage scatters wildly, hitting random targets",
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
                caption: "Arcane surge",
                attribute_check: STR,
                success: HeroSkillActionResult {
                    caption: "A powerful surge of arcane energy overwhelms the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(SkillEffectImpactTarget::Enemy),
                        }
                    ],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The surge is powerful but difficult to control",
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
                    caption: "The arcane surge backfires spectacularly",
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