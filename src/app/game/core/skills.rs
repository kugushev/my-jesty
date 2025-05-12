use crate::app::game::core::skills::conjuration::Conjuration;
use alloc::vec;
use alloc::vec::Vec;
use crate::app::game::core::heroes_info::HeroesInfo;
use crate::app::game::core::skills::hero_skill::HeroSkill;

mod conjuration;
mod hero_skill;

pub struct Skills {
    conjurations: Vec<Conjuration>,
}

impl Default for Skills {
    fn default() -> Self {
        Skills {
            conjurations: vec![Conjuration::hp_potion()],
        }
    }
}

impl Skills {
    pub fn conjurations(&self) -> &[Conjuration] {
        &self.conjurations
    }

    pub fn hero_skills(&self, heroes: &HeroesInfo) -> &[HeroSkill]{
        todo!()
    }
}
