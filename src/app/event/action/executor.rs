use crate::app::event::action::attribute_check::AttributeCheck;
use crate::app::event::action::consequence::Consequence;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub enum Executor {
    Simple {
        label: String,
        consequences: Vec<Consequence>
    },
    AttributeCheck(AttributeCheck),
}
