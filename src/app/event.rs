pub mod action;
pub mod events;

use alloc::vec;
use crate::app::event::action::Action;

use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use crate::app::event::action::action_result::ActionResult;

#[derive(Deserialize)]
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

    pub fn actions(&self) -> Vec<Action> {
        vec![]
        // self.actions.as_slice()
    }

    pub fn validate(&self) {
        // if self.actions.is_empty() {
        //     println!("VERR: No actions found");
        // }
        //
        // for action in self.actions.iter() {
        //     if matches!(action.success, ActionResult::None) {
        //         println!("VERR: No Succeeded action");
        //     }
        // }
    }
}
