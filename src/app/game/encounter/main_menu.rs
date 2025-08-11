mod battle_log_menu;
mod common;
mod enemy_info_menu;
mod event_menu;
mod hero_info_menu;
mod magic_menu;
pub mod main_menu_intent;
mod narrative_cast_menu;
pub mod zone_info_menu;

use crate::app::app_context::AppContext;
use crate::app::common::v_screen::VScreen;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::event_qte::EventsQte;
use crate::app::game::encounter::events_view::EventsView;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::battle_log_menu::BattleLogMenu;
use crate::app::game::encounter::main_menu::enemy_info_menu::EnemyInfoMenu;
use crate::app::game::encounter::main_menu::event_menu::EventMenu;
use crate::app::game::encounter::main_menu::hero_info_menu::HeroInfoMenu;
use crate::app::game::encounter::main_menu::magic_menu::MagicMenu;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::encounter::main_menu::narrative_cast_menu::CastMenu;
use crate::app::game::encounter::main_menu::zone_info_menu::ZoneInfoMenu;
use crate::app::game::encounter::spells::Spells;
use crate::app::game::game_context::GameContext;
use alloc::boxed::Box;

pub(super) enum MainMenu {
    None,
    HeroInfo(Box<HeroInfoMenu>),
    EnemyInfo(Box<EnemyInfoMenu>),
    ZoneInfo(Box<ZoneInfoMenu>),
    Event(Box<EventMenu>),
    BattleLog(Box<BattleLogMenu>),
    SkillsMenu(Box<MagicMenu>),
    CastMenu(Box<CastMenu>),
}

impl MainMenu {
    pub(crate) fn switch(
        &mut self,
        intent: MainMenuIntent,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &EncounterContext,
    ) {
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
            MainMenuIntent::BattleLog => {
                *self = MainMenu::BattleLog(Box::new(BattleLogMenu::new(enc_ctx)))
            }
            MainMenuIntent::Skills => {
                *self = MainMenu::SkillsMenu(Box::new(MagicMenu::new(game_ctx, enc_ctx)))
            }
            MainMenuIntent::Cast(skill_ref, hand) => {
                *self = MainMenu::CastMenu(Box::new(CastMenu::new(
                    skill_ref.clone(),
                    hand,
                    app_ctx.random(),
                )))
            }
        }
    }

    pub(crate) fn update(
        &mut self,
        v_screen: &VScreen,
        heroes: &mut Heroes,
        enemies: &mut Enemies,
        events: &mut EventsView,
        qte: &mut EventsQte,
        casts: &mut Spells,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext,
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
                model.update(heroes, app_ctx, game_ctx);
            }
            MainMenu::EnemyInfo(model) => {
                model.update(app_ctx, game_ctx);
            }
            MainMenu::ZoneInfo(model) => {
                model.update(v_screen, app_ctx, game_ctx, enc_ctx);
            }
            MainMenu::Event(model) => {
                model.update(heroes, enemies, events, qte, app_ctx, game_ctx, enc_ctx);
            }
            MainMenu::BattleLog(model) => model.update(app_ctx),
            MainMenu::SkillsMenu(model) => model.update(casts, app_ctx, game_ctx, enc_ctx),
            MainMenu::CastMenu(model) => model.update(casts, app_ctx, game_ctx, enc_ctx),
        }
    }

    fn use_default_b(&self) -> bool {
        match self {
            MainMenu::Event(_) => false,
            _ => true,
        }
    }
}
