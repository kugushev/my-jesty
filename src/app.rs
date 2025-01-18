pub mod app_context;
pub mod app_state;
pub mod game;
pub mod home;

use crate::app::app_context::AppContext;
use crate::app::app_state::AppState;
use pd::display::Display;
use pd::sys::EventLoopCtrl;
use pd::system::event::SystemEvent;
use pd::system::prelude::*;
use pd::system::update::Update;

pub struct App {
    context: AppContext,
    state: AppState,
}

impl App {
    pub(super) fn new() -> Self {
        Self {
            context: AppContext::new(),
            state: Default::default(),
        }
    }

    pub(super) fn event(&'static mut self, event: SystemEvent) -> EventLoopCtrl {
        match event {
            // Initial setup
            SystemEvent::Init => {
                // Set FPS to 30
                Display::Default().set_refresh_rate(30.0);
                // Register our update handler that defined below
                self.set_update_handler();
                println!("Game init complete");
            }
            // TODO: React to other events
            _ => {}
        }
        EventLoopCtrl::Continue
    }
}

impl Update for App {
    fn update(&mut self) -> UpdateCtrl {
        let ctx = &mut self.context;
        ctx.before_update();
        
        self.state.update(ctx);

        UpdateCtrl::Continue
    }
}
