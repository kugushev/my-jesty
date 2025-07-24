use crate::app::game::core::character::character_stats::CharacterStats;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::utils::SimpleRand;
use alloc::format;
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
    pub fn gain_exp(
        &mut self,
        mut stats: RefMut<CharacterStats>,
        random: &mut SimpleRand,
        id: HeroID,
        enc_ctx: &mut EncounterContext,
    ) {
        if self.hp_gain_frozen {
            return;
        }

        // consider lvl up on each EXP income
        let level = stats.level().increment();

        enc_ctx.log(format!("Hero {} leveled up: {}", id.name(), level.value()));
        stats.set_level(random, level);
        stats.feats_mut().level_up(random, level, enc_ctx);
    }

    pub(super) fn freeze(&mut self) {
        self.hp_gain_frozen = true;
    }

    pub(super) fn unfreeze(&mut self) {
        self.hp_gain_frozen = false;
    }
}
