use crate::app::game::core::character::character_stats::CharacterStats;
use crate::utils::SimpleRand;
use core::cell::RefMut;

pub struct HeroExp {
    hp_gain_frozen: bool,
}

impl Default for HeroExp {
    fn default() -> Self {
        Self {
            hp_gain_frozen: false,
        }
    }
}

impl HeroExp {
    pub fn gain_exp(&mut self, mut stats: RefMut<CharacterStats>, random: &mut SimpleRand) {
        if self.hp_gain_frozen {
            return;
        }

        // consider lvl up on each EXP income
        let level = stats.level().increment();
        stats.set_level(random, level);
    }

    pub(super) fn freeze(&mut self) {
        self.hp_gain_frozen = true;
    }

    pub(super) fn unfreeze(&mut self) {
        self.hp_gain_frozen = false;
    }
}
