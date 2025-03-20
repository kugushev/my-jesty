pub mod app_context;
pub mod app_state;
pub mod campaign;
mod common;
pub mod game;
pub mod home;
mod intro;

use crate::app::app_context::AppContext;
use crate::app::app_state::{AppState, AppStateIntent};
use core::ffi::c_float;
use pd::display::Display;
use pd::graphics::color::Color;
use pd::graphics::Graphics;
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
        let gfx = Graphics::Cached();
        gfx.clear(Color::WHITE);

        self.state = match next_scene {
            AppStateIntent::Home => AppState::home(),
            AppStateIntent::Intro(campaign) => AppState::intro(campaign),
            AppStateIntent::Game(campaign, heroes) => AppState::game(campaign, heroes),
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
