pub mod action;

use crate::app::event::action::Action;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone)]
pub struct Event {
    pub caption: String,
    pub description: String,
    pub actions: Vec<Action>,
}

impl Event {
    pub fn new(caption: String, description: String, actions: Vec<Action>) -> Self {
        Self {
            caption,
            description,
            actions,
        }
    }
}
