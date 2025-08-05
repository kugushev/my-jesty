use crate::app::game::core::magic::skill_effect_impact::SkillEffectImpact;
use crate::app::game::core::magic::skill_effect_value::SkillEffectValue;
use crate::app::game::core::magic::spell::{Spell, SpellKind};
use crate::app::game::core::magic::spell_difficulty::SpellDifficulty;
use crate::app::game::core::magic::spell_target::SpellTarget;
use crate::app::game::core::magic::Magic;
use crate::app::game::encounter::heroes::hero::Hero;
use crate::utils::SimpleRand;
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::fmt::Display;

pub mod magic_missile;

#[derive(Clone)]
pub struct NarrativeSpell {
    pub name: &'static str,
    pub description: &'static str,
    pub mana_cost: f32,
    pub target: SpellTarget,
    pub actions: Vec<SpellAction>,
}

impl NarrativeSpell {
    pub fn skill_complexity(hero: &Hero) -> u32 {
        hero.character().stats().borrow().level().value()
    }
}

impl Spell for NarrativeSpell {
    fn name(&self) -> &'static str {
        self.name
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn mana_cost(&self) -> Option<f32> {
        Some(self.mana_cost)
    }

    fn target(&self) -> SpellTarget {
        self.target
    }

    fn kind(&self) -> SpellKind {
        SpellKind::NarrativeSpell
    }

    fn as_narrative_spell(&self) -> Option<&NarrativeSpell> {
        Some(&self)
    }

    fn clone_box(&self) -> Box<dyn Spell> {
        Box::new(self.clone())
    }
}

#[derive(Clone)]
pub struct SpellAction {
    pub caption: &'static str,
    pub difficulty: SpellDifficulty,
    pub success: SpellActionResult,
    pub partial_success: SpellActionResult,
    pub failure: SpellActionResult,
}

impl SpellAction {
    pub(crate) fn execute(&self, rand: &mut SimpleRand, magic: &Magic) -> &SpellActionResult {
        // success
        let success = magic.power.roll(&self.difficulty, rand);
        if success {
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
pub struct SpellActionResult {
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
