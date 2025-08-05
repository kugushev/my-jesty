use crate::app::game::core::magic::spell::{Spell, SpellKind};
use crate::app::game::core::magic::spell_target::SpellTarget;
use alloc::boxed::Box;

#[derive(Clone)]
pub struct TrueSight {
    name: &'static str,
    description: &'static str,
}

impl Default for TrueSight {
    fn default() -> Self {
        Self {
            name: "True Sight",
            description: "Retrieve the detailed information from hero, enemy, location, etc. Also, allows you to interact with events (? mark)",
        }
    }
}

impl Spell for TrueSight {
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
        SpellKind::TrueSight
    }

    fn clone_box(&self) -> Box<dyn Spell> {
        Box::new(self.clone())
    }
}
