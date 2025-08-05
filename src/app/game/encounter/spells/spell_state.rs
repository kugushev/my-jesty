use crate::app::game::core::level::Level;
use crate::app::game::core::magic::spell::Spell;
use alloc::boxed::Box;

pub struct SpellState {
    spell: Box<dyn Spell>,
    mana: f32,
}

impl SpellState {
    pub fn new(spell: &Box<dyn Spell>, level: Level) -> Self {
        Self {
            spell: spell.clone_box(),
            mana: level.value() as f32,
        }
    }

    pub fn spell(&self) -> &Box<dyn Spell> {
        &self.spell
    }

    pub fn add_mana(&mut self, income: f32) {
        self.mana += income;
    }

    pub fn casts(&self) -> f32 {
        if let Some(cost) = self.spell.mana_cost() {
            self.mana / cost
        } else {
            f32::MAX
        }
    }

    pub fn is_enough_mana(&self) -> bool {
        self.casts() > 1.0
    }

    pub fn on_cast(&mut self) {
        if let Some(cost) = self.spell.mana_cost() {
            self.mana -= cost;
        }
    }
}
