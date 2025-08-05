use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use crate::app::game::core::magic::narrative_spell::{
    HeroSkillActionResultEffect, NarrativeSpell, SpellAction, SpellActionResult,
};
use crate::app::game::core::magic::skill_distance::SkillDistance::*;
use crate::app::game::core::magic::skill_effect_impact::SkillEffectImpact::*;
use crate::app::game::core::magic::skill_effect_impact::SkillEffectImpactAoeRadius::*;
use crate::app::game::core::magic::skill_effect_impact::SkillEffectImpactTarget;
use crate::app::game::core::magic::skill_effect_value::SkillEffectValue;
use crate::app::game::core::magic::spell_difficulty::SpellDifficulty;
use crate::app::game::core::magic::spell_target::SpellTarget;
use alloc::vec;
use SkillEffectImpactTarget::{Any, Enemy, Hero};
use SkillEffectValue::*;
use SpellTarget::*;

pub fn magic_missile() -> NarrativeSpell {
    NarrativeSpell {
        name: "Magic Missile",
        description: "Create a missile from pure magic and...",
        mana_cost: 10.0,
        target: EnemyUnit,
        actions: vec![
            SpellAction {
                caption: "Throw to an enemy",
                difficulty: SpellDifficulty::new(1),
                success: SpellActionResult {
                    caption: "The missile successfully hit the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: First(Enemy),
                        }],
                },
                partial_success: SpellActionResult {
                    caption:
                        "You missed, but the missile has been exploded and damaged everyone in the area",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: MediumDamage,
                            impact: AOE(Any, Small)
                        }],
                },
                failure: SpellActionResult {
                    caption: "You missed",
                    effects: vec![],
                },
            },
            SpellAction {
                caption: "Launch two homing missiles",
                difficulty: SpellDifficulty::new(2),
                success: SpellActionResult {
                    caption: "Both the seeking missiles found the target",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: Random(Enemy, Big),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: Random(Enemy, Big),
                        }
                    ],
                },
                partial_success: SpellActionResult {
                    caption: "The missiles gone wild and hit random targets",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: Random(Any, Big)
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: Random(Any, Big)
                        },
                    ],
                },
                failure: SpellActionResult {
                    caption: "You failed with controlling the missiles, so they hit heroes",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: Random(Hero, Big),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: Random(Hero, Big),
                        }
                    ],
                },
            },
            SpellAction {
                caption: "Trigger an unstable incantation",
                difficulty: SpellDifficulty::new(3),
                success: SpellActionResult {
                    caption: "Inflicts the critical damage to the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: CriticalDamage,
                            impact: First(Enemy),
                        }],
                },
                partial_success: SpellActionResult {
                    caption: "Inflicts the small damage to the enemy and heal the others around",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: First(Enemy),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: AOE(Any, Small),
                        },
                    ],
                },
                failure: SpellActionResult {
                    caption: "The wild magic heals the enemy and inflicts medium damage to a hero",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            value: SmallHeal,
                            impact: First(Enemy),
                        },
                        HeroSkillActionResultEffect {
                            value: SmallDamage,
                            impact: Random(Hero, Big),
                        },
                    ],
                },
            }
        ],
    }
}
