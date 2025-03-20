use crate::app::app_context::AppContext;
use crate::app::campaign::Campaign;
use crate::app::game::common::heroes_info::HeroesInfo;
use crate::app::game::Game;
use crate::app::home::Home;
use crate::app::intro::Intro;
use alloc::boxed::Box;
use pd::sys::ffi::PDSystemEvent;

pub enum AppState {
    Home(Box<Home>),
    Intro(Box<Intro>),
    Game(Box<Game>),
}

#[derive(Clone)]
pub enum AppStateIntent {
    Home,
    Intro(Campaign),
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

    pub(super) fn intro(campaign: Campaign) -> Self {
        Self::Intro(Box::new(Intro::new(campaign)))
    }

    pub(super) fn game(campaign: Campaign, heroes: HeroesInfo) -> Self {
        Self::Game(Box::new(Game::new(campaign, heroes)))
    }

    pub(super) fn update(&mut self, ctx: &mut AppContext) {
        match self {
            AppState::Home(home) => {
                home.update(ctx);
            }
            AppState::Intro(intro) => {
                intro.update(ctx);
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
