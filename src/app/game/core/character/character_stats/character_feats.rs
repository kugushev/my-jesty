use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::core::level::Level;
use crate::app::game::core::skills::hero_skill::arcane_blast::arcane_blast;
use crate::app::game::core::skills::hero_skill::fireball::fireball;
use crate::app::game::core::skills::hero_skill::frost_nova::frost_nova;
use crate::app::game::core::skills::hero_skill::healing_aura::healing_aura;
use crate::app::game::core::skills::hero_skill::healing_touch::healing_touch;
use crate::app::game::core::skills::hero_skill::ice_spike::ice_spike;
use crate::app::game::core::skills::hero_skill::lightning_bolt::lightning_bolt;
use crate::app::game::core::skills::hero_skill::magic_missile::magic_missile;
use crate::app::game::core::skills::hero_skill::mighty_cleave::mighty_cleave;
use crate::app::game::core::skills::hero_skill::mind_spike::mind_spike;
use crate::app::game::core::skills::hero_skill::rallying_cry::rallying_cry;
use crate::app::game::core::skills::hero_skill::shadow_strike::shadow_strike;
use crate::app::game::core::skills::hero_skill::thunderous_smash::thunderous_smash;
use crate::app::game::core::skills::hero_skill::venomous_strike::venomous_strike;
use crate::app::game::core::skills::hero_skill::whirlwind::whirlwind;
use crate::app::game::core::skills::hero_skill::HeroSkill;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::utils::SimpleRand;
use alloc::vec::Vec;
use alloc::{format, vec};

pub struct CharacterFeats {
    skills: Vec<HeroSkill>,
    vacant_skills: Vec<HeroSkill>,
    progression: u32,
    // todo: add passive feats
}

impl CharacterFeats {
    pub(super) fn new(class: CharacterClass, random: &mut SimpleRand) -> Self {
        let mut vacant_skills = match class {
            CharacterClass::Rogue => vec![
                venomous_strike(),
                shadow_strike(),
                mind_spike(),
                whirlwind(),
                healing_touch(),
            ],
            CharacterClass::Warrior => vec![
                whirlwind(),
                rallying_cry(),
                thunderous_smash(),
                mighty_cleave(),
            ],
            CharacterClass::Mage => vec![
                arcane_blast(),
                fireball(),
                frost_nova(),
                ice_spike(),
                lightning_bolt(),
                magic_missile(),
                mind_spike(),
            ],
            CharacterClass::Militia => vec![
                healing_aura(),
                healing_touch(),
                rallying_cry(),
                thunderous_smash(),
                mighty_cleave(),
            ],
            _ => vec![],
        };

        let mut skills = vec![];
        if let Some(first_skill) = take_random_skill(&mut vacant_skills, random) {
            skills.push(first_skill);
        }

        const MAX_LEVEL: u32 = 20;
        let progression = if vacant_skills.len() > 0 {
            MAX_LEVEL / vacant_skills.len() as u32
        } else {
            u32::MAX
        };

        Self {
            skills,
            vacant_skills,
            progression,
        }
    }

    pub fn skills(&self) -> &[HeroSkill] {
        &self.skills
    }

    pub(crate) fn level_up(
        &mut self,
        random: &mut SimpleRand,
        new_level: Level,
        enc_ctx: &mut EncounterContext,
    ) {
        if new_level.value() % self.progression != 0 {
            return;
        }

        let new_skill = take_random_skill(&mut self.skills, random);
        if let Some(skill) = new_skill {
            enc_ctx.log(format!("New skill {}", skill.name));
            self.skills.push(skill);
        }
    }
}

fn take_random_skill(
    vacant_skills: &mut Vec<HeroSkill>,
    random: &mut SimpleRand,
) -> Option<HeroSkill> {
    if vacant_skills.len() == 0 {
        return None;
    }

    let index = random.next() as usize % vacant_skills.len();
    let skill = vacant_skills.swap_remove(index);
    Some(skill)
}
