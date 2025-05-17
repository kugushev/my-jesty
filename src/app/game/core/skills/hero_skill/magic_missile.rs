use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use crate::app::game::core::skills::hero_skill::{
    HeroSkill, HeroSkillAction, HeroSkillActionResult, HeroSkillActionResultEffect,
};
use crate::app::game::core::skills::skill_distance::SkillDistance::*;
use crate::app::game::core::skills::skill_effect::SkillEffect;
use crate::app::game::core::skills::skill_radius::SkillRadius::*;
use crate::app::game::core::skills::skill_target::SkillTarget;
use alloc::vec;
use SkillEffect::*;
use SkillTarget::*;

pub fn magic_missile() -> HeroSkill {
    HeroSkill {
        name: "Magic Missile",
        description: "Create a missile from pure magic and...",
        actions: vec![
            HeroSkillAction {
                caption: "Throw to an enemy",
                attribute_check: AGL,
                distance: Zone,
                success: HeroSkillActionResult {
                    caption: "The hero successfully hit the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: MediumDamage,
                            target: UnderCursorFirstEnemy,
                            radius: Point,
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption:
                        "The hero missed, but the missile has been exploded and damaged everyone in the area",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: MediumDamage,
                            target: UnderCursorAllEnemies,
                            radius: HalfWidth,
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "The hero missed",
                    effects: vec![],
                },
            },
            HeroSkillAction {
                caption: "Launch to seek an enemy",
                attribute_check: INT,
                distance: TwoZones,
                success: HeroSkillActionResult {
                    caption: "The seeking missile found his target",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: SmallDamage,
                            target: AroundHeroFirstEnemy,
                            radius: Width,
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The seeking missile found his target, but exhaust damaged the hero",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: SmallDamage,
                            target: AroundHeroFirstEnemy,
                            radius: Width,
                        },
                        HeroSkillActionResultEffect {
                            effect: SmallDamage,
                            target: SenderHimself,
                            radius: Point,
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The seeking missile found his target, but it is our ally",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: SmallDamage,
                            target: AroundHeroRandomAlly,
                            radius: Width,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Throw under the hero foot to initiate explosion in the area around",
                attribute_check: LCK,
                distance: Zero,
                success: HeroSkillActionResult {
                    caption: "The hero damaged all enemies in the area",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: SmallDamage,
                            target: AroundHeroAllEnemies,
                            radius: Width,
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The hero damaged all enemies in the area,... and allies,... and the hero",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: SmallDamage,
                            target: AroundHeroAllAllies,
                            radius: Width,
                        },
                        HeroSkillActionResultEffect {
                            effect: SmallDamage,
                            target: SenderHimself,
                            radius: Point,
                        },
                    ],
                },
                failure: HeroSkillActionResult {
                    caption: "The explosion damaged only the hero",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: SmallDamage,
                            target: SenderHimself,
                            radius: Width,
                        }],
                },
            }
        ],
    }
}
