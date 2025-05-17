use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::skills::conjuration::Conjuration;
use crate::app::game::core::skills::hero_skill::HeroSkill;
use alloc::format;
use alloc::string::String;

pub enum SkillToCast {
    Conjuration(Conjuration),
    HeroSkill(HeroSkill, HeroID),
}

impl SkillToCast {
    pub fn name(&self) -> String {
        match self {
            SkillToCast::Conjuration(id) => format!("Conjure {}", id.name()),
            SkillToCast::HeroSkill(id, hero) => format!("{} by {}", id.name, hero.name()),
        }
    }
}
