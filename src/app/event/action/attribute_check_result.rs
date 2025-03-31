use crate::app::event::action::consequence::Consequence;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct AttributeCheckResult(String, Vec<Consequence>);

impl AttributeCheckResult {
    pub fn new(label: String, also: Vec<Consequence>) -> Self {
        Self(label, also)
    }

    pub fn label(&self) -> &str {
        &self.0
    }
    pub fn also(&self) -> &Vec<Consequence> {
        &self.1
    }
}
