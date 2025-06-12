use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::core::skills::hero_skill::fireball::fireball;
use crate::app::game::core::skills::hero_skill::healing_touch::healing_touch;
use crate::app::game::core::skills::hero_skill::ice_spike::ice_spike;
use crate::app::game::core::skills::hero_skill::lightning_bolt::lightning_bolt;
use crate::app::game::core::skills::hero_skill::magic_missile::magic_missile;
use crate::app::game::core::skills::hero_skill::shadow_strike::shadow_strike;
use crate::app::game::core::skills::hero_skill::whirlwind::whirlwind;
use crate::app::game::core::skills::hero_skill::HeroSkill;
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
            CharacterClass::Rogue => {}
            CharacterClass::Warrior => {}
            CharacterClass::Mage => {
                feats.skills.push(magic_missile());
                feats.skills.push(fireball());
                feats.skills.push(ice_spike());
                feats.skills.push(lightning_bolt());
                feats.skills.push(healing_touch());
                feats.skills.push(shadow_strike());
                feats.skills.push(whirlwind());
            }
            CharacterClass::Militia => {}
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
