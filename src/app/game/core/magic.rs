use crate::app::game::core::magic::conjuration::Conjuration;
use crate::app::game::core::magic::magic_power::MagicPower;
use crate::app::game::core::magic::narrative_spell::magic_missile::magic_missile;
use crate::app::game::core::magic::spell::Spell;
use crate::app::game::core::magic::true_sight::TrueSight;
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

pub mod conjuration;
pub mod magic_power;
pub mod narrative_spell;
pub mod skill_distance;
pub mod skill_effect_impact;
pub mod skill_effect_value;
pub mod skill_id;
pub mod spell;
pub mod spell_difficulty;
pub mod spell_target;
pub mod true_sight;

pub struct Magic {
    book: Vec<Box<dyn Spell>>,
    power: MagicPower,
}

impl Default for Magic {
    fn default() -> Self {
        Magic {
            book: vec![
                Box::new(TrueSight::default()),
                Box::new(Conjuration::hp_potion()),
                Box::new(magic_missile()),
            ],
            power: MagicPower::default(),
        }
    }
}

impl Magic {
    pub fn book(&self) -> &Vec<Box<dyn Spell>> {
        &self.book
    }

    pub fn power(&self) -> &MagicPower {
        &self.power
    }
}
