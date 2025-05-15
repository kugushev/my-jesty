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
                attribute_check: vec![AGL],
                distance: Zone,
                success: HeroSkillActionResult {
                    caption: "You successfully hit the enemy",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: MediumDamage,
                            target: UnderCursorFirstEnemy,
                            radius: Point,
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption:
                        "You missed, but the missile has been exploded and damaged everyone in the area",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: MediumDamage,
                            target: UnderCursorAllEnemies,
                            radius: HalfWidth,
                        }],
                },
                failure: HeroSkillActionResult {
                    caption: "You missed",
                    effects: vec![],
                },
            },
            HeroSkillAction {
                caption: "Launch to seek an enemy",
                attribute_check: vec![INT],
                distance: TwoZones,
                success: HeroSkillActionResult {
                    caption: "The seeking missile found his target",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: SmallDamage,
                            target: AroundHeroFirstEnemy,
                            radius: Point,
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "The seeking missile found his target, but exhaust damaged you",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: SmallDamage,
                            target: AroundHeroFirstEnemy,
                            radius: Point,
                        },
                        HeroSkillActionResultEffect {
                            effect: SmallDamage,
                            target: SkillTarget::SenderHimself,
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
                            radius: Point,
                        }],
                },
            },
            HeroSkillAction {
                caption: "Throw under you foot to initiate explosion in the area around",
                attribute_check: vec![LCK],
                distance: Zero,
                success: HeroSkillActionResult {
                    caption: "You damaged all enemies in the area",
                    effects: vec![
                        HeroSkillActionResultEffect {
                            effect: SmallDamage,
                            target: AroundHeroAllEnemies,
                            radius: Width,
                        }],
                },
                partial_success: HeroSkillActionResult {
                    caption: "You damaged all enemies in the area,... and allies,... and yourself",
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
                    caption: "The explosion damaged only you",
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
