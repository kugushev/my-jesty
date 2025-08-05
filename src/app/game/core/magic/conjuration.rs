use crate::app::game::core::magic::spell::{Spell, SpellKind};
use crate::app::game::core::magic::spell_target::SpellTarget;
use alloc::boxed::Box;

#[derive(Clone)]
pub struct Conjuration {
    name: &'static str,
    description: &'static str,
    mana: f32,
}

impl Conjuration {
    pub fn hp_potion() -> Conjuration {
        Conjuration {
            name: "HP Potion",
            description: "Conjure HP Potion and drop it to the battlefield.\nHeroes consider HP Potions as very attractive and prefer to take it as soon as possible.\n Heroes drinks potions on they own and it restores the full amount of HP",
            mana: 1.0,
        }
    }

    pub fn name(&self) -> &'static str {
        &self.name
    }

    pub fn description(&self) -> &'static str {
        &self.description
    }
}

impl Spell for Conjuration {
    fn name(&self) -> &'static str {
        self.name
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn mana_cost(&self) -> Option<f32> {
        Some(self.mana)
    }

    fn target(&self) -> SpellTarget {
        SpellTarget::Point
    }

    fn kind(&self) -> SpellKind {
        SpellKind::Conjuration
    }

    fn clone_box(&self) -> Box<dyn Spell> {
        Box::new(self.clone())
    }
}
