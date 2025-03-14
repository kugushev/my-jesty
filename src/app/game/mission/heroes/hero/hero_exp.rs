use crate::app::game::character::character_stats::CharacterStats;
use crate::utils::SimpleRand;
use core::cell::{Ref, RefMut};

pub struct HeroExp {
    level: i32,
    hp_gain_frozen: bool,
}

impl Default for HeroExp {
    fn default() -> Self {
        Self {
            level: 1,
            hp_gain_frozen: false,
        }
    }
}

impl HeroExp {
    pub fn level(&self) -> i32 {
        self.level
    }

    pub fn level_up(&mut self, mut stats: RefMut<CharacterStats>, random: &mut SimpleRand) {
        if self.hp_gain_frozen {
            return;
        }

        self.level += 1;
        stats.on_level_up(random);
    }

    pub(super) fn freeze(&mut self) {
        self.hp_gain_frozen = true;
    }

    pub(super) fn unfreeze(&mut self) {
        self.hp_gain_frozen = false;
    }
}
