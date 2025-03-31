use crate::app::event::action::attribute_check::AttributeCheck;
use crate::app::event::action::consequence::Consequence;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub enum Executor {
    Simple(String, Vec<Consequence>),
    AttributeCheck(AttributeCheck),
}
