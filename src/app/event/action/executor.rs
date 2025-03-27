use crate::app::event::action::consequence::Consequence;
use crate::app::event::action::attribute_check::AttributeCheck;
use alloc::vec::Vec;

#[derive(Clone)]
pub enum Executor {
    Simple(&'static str, Vec<Consequence>),
    AttributeCheck(AttributeCheck),
}
