use crate::app::game::core::level::Level;
use crate::app::game::core::magic::conjuration::Conjuration;
use crate::app::game::core::magic::spell::Spell;
use crate::app::game::encounter::spells::spell_state::SpellState;
use crate::app::game::encounter::spells::spell_state_ref::SpellStateRef;
use crate::app::game::game_context::GameContext;
use alloc::boxed::Box;
use alloc::vec::Vec;

pub struct SpellsState {
    spells: Vec<SpellStateRef>,
}

impl SpellsState {
    pub fn new(level: Level, game_ctx: &mut GameContext) -> Self {
        let spells = game_ctx
            .magic()
            .book()
            .iter()
            .map(|s| {
                let state = SpellState::new(&s, level);
                SpellStateRef::new(state)
            })
            .collect();

        Self { spells }
    }

    pub fn spells(&self) -> &Vec<SpellStateRef> {
        &self.spells
    }

    pub fn get_initial_spells(&self) -> (SpellStateRef, SpellStateRef) {
        if self.spells.len() < 2 {
            println!("No spells found");
            let default_level = Level::new(1);
            let default: Box<dyn Spell> = Box::new(Conjuration::hp_potion());
            let default_state = SpellStateRef::new(SpellState::new(&default, default_level));
            return (default_state.clone(), default_state);
        }

        (self.spells[0].clone(), self.spells[1].clone())
    }
}
