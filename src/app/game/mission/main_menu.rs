mod inventory;
pub mod main_menu_intent;

use crate::app::app_context::AppContext;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::main_menu::inventory::Inventory;
use crate::app::game::mission::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::mission::mission_context::MissionContext;
use crate::app::game::mission::player_squad::PlayerSquad;
use alloc::boxed::Box;

pub(super) enum MainMenu {
    None,
    Inventory(Box<Inventory>),
    // todo: EnemyInfo()
}

impl MainMenu {
    pub(crate) fn switch(&mut self, intent: MainMenuIntent) {
        match intent {
            MainMenuIntent::NotSpecified => {}
            MainMenuIntent::BackToGame => {
                *self = MainMenu::None
            }
            MainMenuIntent::Inventory(heroId) => {
                *self = MainMenu::Inventory(Box::new(Inventory::new(heroId)))
            }
        }
    }

    pub(crate) fn update(
        &mut self,
        player_squad: &mut PlayerSquad,
        mission_ctx: &mut MissionContext,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        let tracker = app_ctx.buttons_tracker();
        if tracker.b().pressed_this_frame() {
            mission_ctx.open_menu(MainMenuIntent::BackToGame);
            return;
        }

        match self {
            MainMenu::None => {
                println!("None menu should not be called")
            }
            MainMenu::Inventory(inventory) => {
                inventory.update(player_squad, app_ctx, game_ctx);
            }
        }
    }
}
