pub mod app_context;
pub mod app_state;
pub mod campaign;
mod common;
mod event;
pub mod game;
pub mod home;

use crate::app::app_context::AppContext;
use crate::app::app_state::{AppState, AppStateIntent};
use crate::app::common::ui::clear_screen;
use core::ffi::c_float;
use pd::display::Display;
use pd::sprite::update_and_draw_sprites;
use pd::sys::EventLoopCtrl;
use pd::system::event::SystemEvent;
use pd::system::prelude::*;
use pd::system::update::Update;

pub const APP_FPS: i32 = 50;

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
            SystemEvent::Init => {
                Display::Default().set_refresh_rate(APP_FPS as c_float);
                self.set_update_handler();
                println!("Game init complete");
            }
            _ => self.on_event(event),
        }
        EventLoopCtrl::Continue
    }

    fn change_scene(&mut self, next_scene: AppStateIntent) {
        clear_screen();

        let state = match next_scene {
            AppStateIntent::Home => Ok(AppState::home()),
            AppStateIntent::Game(campaign, heroes) => AppState::game(campaign, heroes),
        };
        match state {
            Ok(state) => self.state = state,
            Err(error) => {
                // todo: show user
                println!("Error while opening scene {}", error);
            }
        }
    }

    fn on_event(&mut self, event: SystemEvent) {
        let ctx = &mut self.context;
        self.state.on_event(event, ctx);
    }
}

impl Update for App {
    fn update(&mut self) -> UpdateCtrl {
        let ctx = &mut self.context;
        ctx.before_update();

        self.state.update(ctx);

        update_and_draw_sprites();

        let next_scene = ctx.after_update();

        if let Some(next_scene) = next_scene {
            self.change_scene(next_scene);
        }

        System::Cached().draw_fps(0, 0);

        UpdateCtrl::Continue
    }
}
