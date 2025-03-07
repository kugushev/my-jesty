use crate::app::app_context::AppContext;
use crate::app::game::Game;
use crate::app::home::Home;
use alloc::boxed::Box;
use pd::sys::ffi::PDSystemEvent;

pub enum AppState {
    Home(Box<Option<Home>>),
    Game(Box<Game>),
}

#[derive(Debug, Copy, Clone)]
pub enum AppStateIntent {
    Home,
    Game,
}

impl Default for AppState {
    fn default() -> Self {
        Self::game()
    }
}

impl AppState {
    pub(super) fn home() -> Self {
        Self::Home(Box::new(None))
    }

    pub(super) fn game() -> Self {
        Self::Game(Box::new(Game::new()))
    }

    pub(super) fn update(&mut self, ctx: &mut AppContext) {
        match self {
            AppState::Game(game) => {
                game.update(ctx);
            }
            AppState::Home(home) => {
                if home.is_none() {
                    *home = Box::new(Some(Home::new()));
                }

                if let Some(home) = home.as_mut() {
                    home.update(ctx);
                }
            }
        }
    }

    pub(super) fn on_event(&mut self, event: PDSystemEvent, ctx: &mut AppContext) {
        match self {
            AppState::Game(game) => {
                game.on_event(event, ctx);
            }
            AppState::Home(home) => {}
        }
    }
}
