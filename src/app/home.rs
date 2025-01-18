use alloc::ffi::NulError;
use pd::graphics;
use pd::graphics::Graphics;
use crate::app::app_context::AppContext;

#[derive(Default)]
pub struct Home {
    initialized: bool,
}

impl Home {
    pub(super) fn new() -> Home {
        Home::default()
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) -> Result<(), NulError> {
        if !self.initialized {
            
            let graphics = Graphics::Default();
            
            graphics.draw_text("New Game", 100, 100)?;
            
            self.initialized = true;
        }
        
        Ok(())
    }
}
