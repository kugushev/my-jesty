use crate::app::game::core::skills::conjuration::Conjuration;
use alloc::vec;
use alloc::vec::Vec;

pub mod conjuration;
pub mod hero_skill;
pub mod skill_distance;
pub mod skill_effect_value;
pub mod skill_id;
pub mod skill_target;
pub mod skill_effect_impact;

pub struct Skills {
    conjurations: Vec<Conjuration>,
}

impl Default for Skills {
    fn default() -> Self {

        Skills { conjurations: vec![Conjuration::hp_potion()] }
    }
}

impl Skills {
    pub fn conjurations(&self) -> &[Conjuration] {
        &self.conjurations
    }
}
