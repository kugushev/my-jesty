use crate::app::game::core::heroes_info::hero_info::HeroInfo;
use crate::app::game::core::heroes_info::HeroesInfo;
use crate::app::game::core::skills::conjuration::Conjuration;
use crate::app::game::core::skills::hero_skill::HeroSkill;
use alloc::vec;
use alloc::vec::Vec;

mod conjuration;
pub mod hero_skill;
mod skill_distance;
mod skill_effect;
mod skill_radius;
mod skill_target;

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
}
