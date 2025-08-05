use crate::app::game::encounter::spells::spell_state::SpellState;
use alloc::rc::Rc;
use core::cell::{RefCell, RefMut};

#[derive(Clone)]
pub struct SpellStateRef(Rc<RefCell<SpellState>>);

impl SpellStateRef {
    pub fn new(state: SpellState) -> Self {
        Self(Rc::new(RefCell::new(state)))
    }

    pub fn borrow_mut(&self) -> RefMut<'_, SpellState> {
        self.0.borrow_mut()
    }
}
