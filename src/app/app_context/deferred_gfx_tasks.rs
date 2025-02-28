use alloc::boxed::Box;
use alloc::vec::Vec;
use core::fmt::Pointer;
use pd::graphics::api::Cache;
use pd::graphics::Graphics;

#[derive(Default)]
pub struct DeferredGfxTasks {
    task: Vec<Box<dyn FnOnce(&mut Graphics<Cache>)>>,
}

impl DeferredGfxTasks {
    pub fn defer(&mut self, task: impl FnOnce(&mut Graphics<Cache>) + 'static) {
        self.task.push(Box::new(task));
    }

    pub(super) fn process_deferred(&mut self) {
        let mut gfx = Graphics::Cached();
        for task in self.task.drain(..) {
            task(&mut gfx)
        }
    }
}
