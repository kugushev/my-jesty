pub mod consequence;
pub mod executor;
pub mod roll;
pub mod attribute_check;
pub mod attribute_check_result;
pub mod attribute_requirements;

use crate::app::event::action::executor::Executor;
use alloc::string::String;

#[derive(Clone)]
pub struct Action {
    caption: String,
    executor: Executor,
}

impl Action {
    pub fn new(caption: String, executor: Executor) -> Self {
        Self { caption, executor }
    }

    pub fn executor(&self) -> &Executor {
        &self.executor
    }
}
