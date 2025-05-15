use crate::app::game::core::skills::conjuration::Conjuration;
use alloc::vec;
use alloc::vec::Vec;
use crate::app::game::core::heroes_info::hero_info::HeroInfo;
use crate::app::game::core::heroes_info::HeroesInfo;
use crate::app::game::core::skills::hero_skill::HeroSkill;

mod conjuration;
pub mod hero_skill;
mod skill_effect;
mod skill_target;
mod skill_distance;
mod skill_radius;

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

    pub fn hero_skills(&self, hero: &HeroInfo) -> &[HeroSkill]{
        todo!()
    }
}
