mod common;
mod enemy_info_menu;
mod event_menu;
mod hero_info_menu;
pub mod main_menu_intent;
pub mod zone_info_menu;

use crate::app::app_context::AppContext;
use crate::app::game::encounter::deck::Deck;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::events_view::EventsView;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::enemy_info_menu::EnemyInfoMenu;
use crate::app::game::encounter::main_menu::event_menu::EventMenu;
use crate::app::game::encounter::main_menu::hero_info_menu::HeroInfoMenu;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::encounter::main_menu::zone_info_menu::ZoneInfoMenu;
use crate::app::game::game_context::GameContext;
use alloc::boxed::Box;
use crate::app::common::v_screen::VScreen;

pub(super) enum MainMenu {
    None,
    HeroInfo(Box<HeroInfoMenu>),
    EnemyInfo(Box<EnemyInfoMenu>),
    ZoneInfo(Box<ZoneInfoMenu>),
    Event(Box<EventMenu>),
}

impl MainMenu {
    pub(crate) fn switch(&mut self, intent: MainMenuIntent) {
        match intent {
            MainMenuIntent::BackToGame => *self = MainMenu::None,
            MainMenuIntent::HeroInfo(hero_id, state, stats) => {
                *self = MainMenu::HeroInfo(Box::new(HeroInfoMenu::new(hero_id, state, stats)))
            }
            MainMenuIntent::EnemyInfo(state, stats) => {
                *self = MainMenu::EnemyInfo(Box::new(EnemyInfoMenu::new(state, stats)))
            }
            MainMenuIntent::ZoneInfo(zone_id, location) => {
                *self = MainMenu::ZoneInfo(Box::new(ZoneInfoMenu::new(zone_id, location)))
            }
            MainMenuIntent::Event(event, zone) => {
                *self = MainMenu::Event(Box::new(EventMenu::new(event, zone)))
            }
        }
    }

    pub(crate) fn update(
        &mut self,
        v_screen: &VScreen,
        player_squad: &mut Heroes,
        deck: &mut Deck,
        events: &mut EventsView,
        enc_ctx: &mut EncounterContext,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        if self.use_default_b() {
            let tracker = app_ctx.buttons_tracker();
            if tracker.b().pressed_this_frame() {
                enc_ctx.open_menu(MainMenuIntent::BackToGame);
                return;
            }
        }

        match self {
            MainMenu::None => {
                println!("None menu should not be called")
            }
            MainMenu::HeroInfo(model) => {
                model.update(player_squad, app_ctx, game_ctx);
            }
            MainMenu::EnemyInfo(model) => {
                model.update(app_ctx, game_ctx);
            }
            MainMenu::ZoneInfo(model) => {
                model.update(v_screen, app_ctx, game_ctx, enc_ctx);
            }
            MainMenu::Event(model) => {
                model.update(player_squad, deck, events, app_ctx, game_ctx, enc_ctx);
            }
        }
    }

    fn use_default_b(&self) -> bool {
        match self {
            MainMenu::HeroInfo(_) => true,
            MainMenu::EnemyInfo(_) => true,
            MainMenu::ZoneInfo(_) => true,
            MainMenu::None => false,
            MainMenu::Event(_) => false,
        }
    }
}
