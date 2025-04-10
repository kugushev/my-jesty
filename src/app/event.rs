pub mod action;
pub mod events;

use crate::app::event::action::Action;

use alloc::vec::Vec;


#[derive(Clone)]
pub struct Event {
    pub(super) caption: &'static str,
    pub(super) description: &'static str,
    pub(super) actions: Vec<Action>,
}

impl Event {
    pub fn caption(&self) -> &str {
        self.caption
    }

    pub fn description(&self) -> &str {
        self.description
    }

    pub fn actions(&self) -> &[Action] {
        self.actions.as_slice()
    }

    pub fn validate(&self) {
        if self.actions.is_empty() {
            println!("VERR: No actions found");
        }

        for _action in self.actions.iter() {
            // todo: add validation
        }
    }
}
