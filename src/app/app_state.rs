use crate::app::app_context::AppContext;
use crate::app::campaign::Campaign;
use crate::app::game::core::heroes_info::HeroesInfo;
use crate::app::game::Game;
use crate::app::home::Home;
use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use pd::sys::ffi::PDSystemEvent;

pub enum AppState {
    Home(Box<Home>),
    Game(Box<Game>),
}

pub enum AppStateIntent {
    Home,
    Game(Campaign, HeroesInfo),
}

impl Default for AppState {
    fn default() -> Self {
        Self::home()
    }
}

impl AppState {
    pub(super) fn home() -> Self {
        Self::Home(Box::new(Home::new()))
    }

    pub(super) fn game(campaign: Campaign, heroes: HeroesInfo) -> Result<Self, String> {
        Ok(Self::Game(Box::new(Game::new(campaign, heroes)?)))
    }

    pub(super) fn update(&mut self, ctx: &mut AppContext) {
        match self {
            AppState::Home(home) => {
                home.update(ctx);
            }
            AppState::Game(game) => {
                game.update(ctx);
            }
        }
    }

    pub(super) fn on_event(&mut self, event: PDSystemEvent, ctx: &mut AppContext) {
        match self {
            AppState::Game(game) => {
                game.on_event(event, ctx);
            }
            _ => {}
        }
    }
}
