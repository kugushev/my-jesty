use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::core::skills::hero_skill::fireball::fireball;
use crate::app::game::core::skills::hero_skill::healing_touch::healing_touch;
use crate::app::game::core::skills::hero_skill::ice_spike::ice_spike;
use crate::app::game::core::skills::hero_skill::lightning_bolt::lightning_bolt;
use crate::app::game::core::skills::hero_skill::magic_missile::magic_missile;
use crate::app::game::core::skills::hero_skill::shadow_strike::shadow_strike;
use crate::app::game::core::skills::hero_skill::whirlwind::whirlwind;
use crate::app::game::core::skills::hero_skill::HeroSkill;

// New skills
use crate::app::game::core::skills::hero_skill::arcane_blast::arcane_blast;
use crate::app::game::core::skills::hero_skill::frost_nova::frost_nova;
use crate::app::game::core::skills::hero_skill::healing_aura::healing_aura;
use crate::app::game::core::skills::hero_skill::mighty_cleave::mighty_cleave;
use crate::app::game::core::skills::hero_skill::mind_spike::mind_spike;
use crate::app::game::core::skills::hero_skill::rallying_cry::rallying_cry;
use crate::app::game::core::skills::hero_skill::thunderous_smash::thunderous_smash;
use crate::app::game::core::skills::hero_skill::venomous_strike::venomous_strike;
use alloc::vec;
use alloc::vec::Vec;

pub struct CharacterFeats {
    skills: Vec<HeroSkill>,
    // todo: add passive feats
}

impl CharacterFeats {
    pub(super) fn new(class: CharacterClass) -> Self {
        let mut feats = Self { skills: vec![] };
        match class {
            CharacterClass::Rogue => {
                // Rogue-specific skills
                feats.skills.push(venomous_strike());
                feats.skills.push(shadow_strike());

                // Some general skills that fit rogue theme
                feats.skills.push(magic_missile());
                feats.skills.push(mind_spike());
            }
            CharacterClass::Warrior => {
                // Warrior-specific skills
                feats.skills.push(mighty_cleave());
                feats.skills.push(thunderous_smash());
                feats.skills.push(rallying_cry());
                feats.skills.push(whirlwind());

                // Some general skills that fit warrior theme
                feats.skills.push(healing_touch());
                feats.skills.push(venomous_strike());
            }
            CharacterClass::Mage => {
                // Original mage skills
                feats.skills.push(magic_missile());
                feats.skills.push(fireball());
                feats.skills.push(ice_spike());
                feats.skills.push(lightning_bolt());
                feats.skills.push(healing_touch());

                // New mage skills
                feats.skills.push(arcane_blast());
                feats.skills.push(mind_spike());
                feats.skills.push(frost_nova());
            }
            CharacterClass::Militia => {
                // Militia gets a mix of basic skills from other classes
                feats.skills.push(healing_aura());
                feats.skills.push(rallying_cry());
                feats.skills.push(magic_missile());
                feats.skills.push(mighty_cleave());
                feats.skills.push(thunderous_smash());
            }
            CharacterClass::Orc => {}
            CharacterClass::Goblin => {}
            CharacterClass::DarkKnight => {}
        };

        feats
    }

    pub fn skills(&self) -> &[HeroSkill] {
        &self.skills
    }
}
