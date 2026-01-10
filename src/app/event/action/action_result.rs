use crate::app::event::action::consequence::Consequence;
use alloc::vec;
use alloc::vec::Vec;

#[derive(Clone)]
pub struct ActionResult {
    pub label: &'static str,
    pub consequences: Vec<Consequence>,
}

impl ActionResult {
    pub fn none() -> ActionResult {
        ActionResult {
            label: "",
            consequences: vec![],
        }
    }

    pub fn new(label: &'static str, consequences: Vec<Consequence>) -> Self {
        ActionResult {
            label,
            consequences,
        }
    }

    pub fn label(&self) -> &'static str {
        self.label
    }

    pub fn consequences(&self) -> &[Consequence] {
        &self.consequences
    }

    pub fn is_none(&self) -> bool {
        self.label == ""
    }

    pub fn destruct(self) -> (&'static str, Vec<Consequence>) {
        (self.label, self.consequences)
    }
}
