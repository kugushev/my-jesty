pub mod action;

use crate::app::common::io::open_text_file;
use crate::app::event::action::Action;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Event {
    caption: String,
    description: String,
    actions: Vec<Action>,
}

impl Event {
    pub fn load(path: &str) -> Option<Self> {
        if let Some(json) = open_text_file(&path) {
            match serde_json::from_str::<Event>(&json) {
                Ok(event) => Some(event),
                Err(err) => {
                    println!("Error on deserializing event: {}", err);
                    None
                }
            }
        } else {
            None
        }
    }

    pub fn caption(&self) -> &str {
        self.caption.as_str()
    }

    pub fn description(&self) -> &str {
        self.description.as_str()
    }

    pub fn actions(&self) -> &[Action] {
        self.actions.as_slice()
    }
}
