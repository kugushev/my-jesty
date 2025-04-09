use crate::app::event::action::consequence::Consequence;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct ActionResult {
    label: String,
    consequences: Vec<Consequence>,
}

impl ActionResult {
    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn consequences(&self) -> &[Consequence] {
        self.consequences.as_slice()
    }
}
