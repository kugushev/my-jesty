use crate::app::event::action::consequence::Consequence;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub enum ActionResult {
    None,
    Result {
        label: &'static str,
        consequences: Vec<i32>,
    },
}

impl ActionResult {
    pub fn has_result(&self) -> bool {
        matches!(self, Self::Result { .. })
    }

    pub fn label(&self) -> &str {
        match self {
            Self::None => "none",
            ActionResult::Result {
                label,
                consequences,
            } => label,
        }
    }

    pub fn consequences(&self) -> Option<&[Consequence]> {
        None
        // match self {
        //     Self::None => None,
        //     ActionResult::Result {
        //         label,
        //         consequences,
        //     } => Some(consequences.as_slice()),
        // }
    }
}
