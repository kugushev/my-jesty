pub mod attribute_check;
pub mod attribute_check_result;
pub mod attribute_requirements;
pub mod consequence;
pub mod executor;
pub mod roll;

use crate::app::event::action::executor::Executor;
use alloc::string::String;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Action {
    caption: String,
    executor: Executor,
}

impl Action {
    pub fn new(caption: String, executor: Executor) -> Self {
        Self { caption, executor }
    }

    pub fn caption(&self) -> &str {
        &self.caption
    }

    pub fn executor(&self) -> &Executor {
        &self.executor
    }
}
