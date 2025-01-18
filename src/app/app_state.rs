use alloc::boxed::Box;
use crate::app::app_context::AppContext;
use crate::app::game::Game;
use crate::app::home::Home;

pub enum AppState {
    Home(Box<Home>),
    Game(Box<Game>),
}

impl Default for AppState {
    fn default() -> Self {
        Self::Home(Box::new(Home::new()))
        // Self::Game(Box::new(Game::new()))
    }
}

impl AppState {
    pub(super) fn update(&mut self, ctx: &mut AppContext) {
        match self {
            AppState::Game(game) => {
                game.update(ctx);
            }
            AppState::Home(home) => {
                home.update(ctx);
            }
        }
    }
}
