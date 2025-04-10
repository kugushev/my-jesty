use crate::app::event::action::consequence::Consequence;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct AttributeCheckResult {
    pub(in crate::app::event) label: String,
    pub(in crate::app::event) consequences: Vec<Consequence>,
}

impl AttributeCheckResult {
    pub fn new(label: String, consequences: Vec<Consequence>) -> Self {
        Self {
            label,
            consequences,
        }
    }

    pub fn label(&self) -> &str {
        &self.label
    }
    pub fn consequences(&self) -> &Vec<Consequence> {
        &self.consequences
    }
}
