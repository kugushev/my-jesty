use crate::app::game::core::magic::spell::{Spell, SpellKind};
use crate::app::game::core::magic::spell_target::SpellTarget;
use alloc::boxed::Box;

#[derive(Clone)]
pub struct Presence {
    name: &'static str,
    description: &'static str,
}

impl Default for Presence {
    fn default() -> Self {
        Self {
            name: "Presence",
            description: "Interact with anything. Retrieve the detailed information from hero, enemy, location, etc. Also, allows you to interact with events (? mark) or collect dropped loot",
        }
    }
}

impl Spell for Presence {
    fn name(&self) -> &'static str {
        self.name
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn mana_cost(&self) -> Option<f32> {
        None
    }

    fn target(&self) -> SpellTarget {
        SpellTarget::Point
    }

    fn kind(&self) -> SpellKind {
        SpellKind::Presence
    }

    fn clone_box(&self) -> Box<dyn Spell> {
        Box::new(self.clone())
    }
}
