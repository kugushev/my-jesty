use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::core::character::character_stats::CharacterStats;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::level::Level;
use crate::utils::SimpleRand;
use alloc::rc::Rc;
use core::cell::{Ref, RefCell};

pub struct HeroInfo {
    id: HeroID,
    class: CharacterClass,
    stats: Rc<RefCell<CharacterStats>>,
}

impl HeroInfo {
    pub(super) fn gen(id: HeroID, class: CharacterClass, random: &mut SimpleRand) -> Self {
        Self {
            id,
            class,
            stats: Rc::new(RefCell::new(CharacterStats::new(
                class,
                random,
                Level::first(),
            ))),
        }
    }

    pub fn id(&self) -> HeroID {
        self.id
    }

    pub fn class(&self) -> CharacterClass {
        self.class
    }

    pub fn stats(&self) -> Ref<'_, CharacterStats> {
        self.stats.borrow()
    }
    pub fn stats_rc(&self) -> Rc<RefCell<CharacterStats>> {
        self.stats.clone()
    }
}
