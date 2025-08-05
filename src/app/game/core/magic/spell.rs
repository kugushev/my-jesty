use crate::app::game::core::magic::narrative_spell::NarrativeSpell;
use crate::app::game::core::magic::spell_target::SpellTarget;
use alloc::boxed::Box;

pub trait Spell {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn mana_cost(&self) -> Option<f32>;
    fn target(&self) -> SpellTarget;
    fn kind(&self) -> SpellKind;
    fn as_narrative_spell(&self) -> Option<&NarrativeSpell> {
        None
    }
    fn clone_box(&self) -> Box<dyn Spell>;
}

#[derive(Copy, Clone)]
pub enum SpellKind {
    Conjuration,
    TrueSight,
    NarrativeSpell,
}