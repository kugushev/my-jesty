use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::core::skills::hero_skill::magic_missile::magic_missile;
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
            CharacterClass::Mage => feats.skills.push(magic_missile()),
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
