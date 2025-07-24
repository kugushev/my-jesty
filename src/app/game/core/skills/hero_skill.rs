use crate::app::game::core::character::character_attribute::CharacterAttribute;
use crate::app::game::core::character::character_stats::CharacterStatsSnapshot;
use crate::app::game::core::skills::skill_distance::SkillDistance;
use crate::app::game::core::skills::skill_effect_value::SkillEffectValue;
use crate::app::game::core::skills::skill_target::SkillTarget;
use crate::app::game::encounter::heroes::hero::Hero;
use crate::utils::SimpleRand;
use alloc::vec::Vec;
use core::fmt::Display;
use crate::app::game::core::skills::skill_effect_impact::SkillEffectImpact;

pub mod magic_missile;
pub mod fireball;
pub mod ice_spike;
pub mod lightning_bolt;
pub mod healing_touch;
pub mod shadow_strike;
pub mod whirlwind;
pub mod arcane_blast;
pub mod frost_nova;
pub mod healing_aura;
pub mod mighty_cleave;
pub mod mind_spike;
pub mod rallying_cry;
pub mod thunderous_smash;
pub mod venomous_strike;

#[derive(Clone)]
pub struct HeroSkill {
    pub name: &'static str,
    pub description: &'static str,
    pub target: SkillTarget,
    pub distance: SkillDistance,
    pub actions: Vec<HeroSkillAction>,
}

impl HeroSkill {
    pub fn skill_complexity(hero: &Hero) -> u32 {
        hero.character().stats().borrow().level().value()
    }
}

#[derive(Clone)]
pub struct HeroSkillAction {
    pub caption: &'static str,
    pub attribute_check: CharacterAttribute,
    pub success: HeroSkillActionResult,
    pub partial_success: HeroSkillActionResult,
    pub failure: HeroSkillActionResult,
}

impl HeroSkillAction {
    pub(crate) fn execute(
        &self,
        character: CharacterStatsSnapshot,
        rand: &mut SimpleRand,
    ) -> &HeroSkillActionResult {
        // success
        let roll = self.attribute_check.roll(character, rand);
        if roll >= character.level.value() as i32 {
            return &self.success;
        }

        // partial success
        if rand.toss_coin() {
            println!("Partial success");
            return &self.partial_success;
        }

        println!("Failure");
        &self.failure
    }
}

#[derive(Clone)]
pub struct HeroSkillActionResult {
    pub caption: &'static str,
    pub effects: Vec<HeroSkillActionResultEffect>,
}

#[derive(Clone)]
pub struct HeroSkillActionResultEffect {
    pub value: SkillEffectValue,
    pub impact: SkillEffectImpact,
}

impl Display for HeroSkillActionResultEffect {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} -> {}", self.value, self.impact)
    }
}
