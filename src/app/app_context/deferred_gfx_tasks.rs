use alloc::boxed::Box;
use alloc::vec::Vec;
use core::fmt::Pointer;
use pd::graphics::api::Cache;
use pd::graphics::text::{load_font, Font};
use pd::graphics::Graphics;

pub struct DeferredGfxTasks {
    task: Vec<Box<dyn FnOnce(&mut Graphics<Cache>)>>,
    font: Font,
}

impl Default for DeferredGfxTasks {
    fn default() -> Self {
        const FONT_PATH: &'static str = "/System/Fonts/Asheville-Sans-14-Light.pft";
        let font = load_font(FONT_PATH).unwrap();
        Self {
            task: Default::default(),
            font,
        }
    }
}

impl DeferredGfxTasks {
    pub fn defer(&mut self, task: impl FnOnce(&mut Graphics<Cache>) + 'static) {
        self.task.push(Box::new(task));
    }

    pub fn default_font(&self) -> &Font {
        &self.font
    }

    pub(super) fn process_deferred(&mut self) {
        let mut gfx = Graphics::Cached();
        for task in self.task.drain(..) {
            gfx.set_font(&self.font);
            task(&mut gfx)
        }
    }
}
