use crate::app::event::action::consequence::Consequence;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone)]
pub struct AttributeCheckResult(String, Vec<Consequence>);

impl AttributeCheckResult {
    pub fn new(label: String, also: Vec<Consequence>) -> Self {
        Self(label, also)
    }
}
