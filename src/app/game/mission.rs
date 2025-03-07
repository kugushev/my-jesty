mod cursor;
mod enemies;
mod foliages;
mod main_menu;
mod map;
pub mod mission_context;
mod npc;
mod player_squad;
mod deck;

use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::VScreen;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::cursor::PlayerCursor;
use crate::app::game::mission::enemies::Enemies;
use crate::app::game::mission::main_menu::MainMenu;
use crate::app::game::mission::map::Map;
use crate::app::game::mission::mission_context::MissionContext;
use crate::app::game::mission::player_squad::PlayerSquad;
use crate::utils::ThatIsFine;
use alloc::boxed::Box;
use alloc::format;
use pd::graphics::Graphics;
use pd::sprite::update_and_draw_sprites;
use pd::sys::ffi::PDSystemEvent;
use pd::system::prelude::{SystemEvent, SystemEventExt};
use crate::app::game::mission::deck::Deck;

pub struct Mission {
    context: MissionContext,
    player_cursor: PlayerCursor,
    v_screen: VScreen,
    map: Map,
    player_squad: PlayerSquad,
    enemies: Enemies,
    main_menu: MainMenu,
    deck: Deck,
}

impl Mission {
    pub(super) fn new(app_ctx: &mut AppContext, game_ctx: &mut GameContext) -> Self {
        const ZONES: i32 = 10;
        let map_spec = MapSpec::new(ZONES);
        let map = Map::new(map_spec, app_ctx, game_ctx);
        let player_squad = PlayerSquad::new(&map, app_ctx, game_ctx);
        let enemies = Enemies::new(&map, app_ctx, game_ctx);
        Self {
            context: Default::default(),
            player_cursor: Default::default(),
            v_screen: VScreen::new(map_spec),
            map,
            player_squad,
            enemies: enemies,
            main_menu: MainMenu::None,
            deck: Deck::default(),
        }
    }

    pub(super) fn on_event(
        &mut self,
        event: SystemEvent,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        if matches!(event, SystemEvent::Pause) {
            self.deck.on_pause(app_ctx, game_ctx);
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        self.main_menu.switch(self.context.take_main_menu_intent());

        if matches!(self.main_menu, MainMenu::None) {
            self.v_screen.update();
            self.map.update(&self.v_screen, app_ctx, game_ctx);
            self.player_squad
                .update(&self.v_screen, &mut self.enemies, app_ctx, game_ctx);
            self.enemies
                .update(&self.v_screen, &mut self.player_squad, app_ctx, game_ctx);
            self.deck.update(app_ctx, game_ctx);

            self.player_cursor.update(
                &self.player_squad,
                &self.enemies,
                &mut self.context,
                app_ctx,
                game_ctx,
            );
        } else {
            self.main_menu
                .update(&mut self.player_squad, &mut self.context, app_ctx, game_ctx);
        }
    }
}
