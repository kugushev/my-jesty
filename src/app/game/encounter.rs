pub mod constants;
mod cursor;
pub mod deck;
pub mod encounter_context;
mod enemies;
pub mod events_view;
mod foliages;
pub mod heroes;
mod main_menu;
pub mod map;
mod npc;
mod player;
mod tracker;

use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::VScreen;
use crate::app::game::core::heroes_info::HeroesInfo;
use crate::app::game::core::level::Level;
use crate::app::game::encounter::cursor::PlayerCursor;
use crate::app::game::encounter::deck::Deck;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::events_view::EventsView;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::MainMenu;
use crate::app::game::encounter::map::Map;
use crate::app::game::encounter::player::Player;
use crate::app::game::encounter::tracker::Tracker;
use crate::app::game::game_context::GameContext;
use pd::system::prelude::{SystemEvent, SystemEventExt};

pub struct Encounter {
    context: EncounterContext,
    player_cursor: PlayerCursor,
    v_screen: VScreen,
    map: Map,
    player: Player,
    heroes: Heroes,
    enemies: Enemies,
    main_menu: MainMenu,
    deck: Deck,
    tracker: Tracker,
    events: EventsView,
}

impl Encounter {
    pub(super) fn new(
        heroes_info: &HeroesInfo,
        level: Level,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) -> Self {
        let current_mission = game_ctx.missions_tracker().current();
        let locations = current_mission.locations();
        let context = EncounterContext::new(locations.clone());
        let map_spec = MapSpec::new(context.locations().len() as i32, level);
        let map = Map::new(&context, map_spec, app_ctx);
        let player_squad = Heroes::new(heroes_info, &map, app_ctx);
        let enemies = Enemies::new(&map, app_ctx, &context);
        let events = EventsView::new(&map, current_mission);
        Self {
            context,
            player_cursor: PlayerCursor::new(map_spec),
            v_screen: VScreen::new(map_spec),
            map,
            player: Default::default(),
            heroes: player_squad,
            enemies,
            main_menu: MainMenu::None,
            deck: Deck::default(),
            tracker: Tracker::default(),
            events,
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
        if let Some(menu) = self.context.take_main_menu_intent() {
            self.main_menu.switch(menu);
        }

        if matches!(self.main_menu, MainMenu::None) {
            self.v_screen.update();
            self.player.update(
                &mut self.map,
                &self.player_cursor,
                &self.v_screen,
                app_ctx,
                game_ctx,
            );
            self.map.update(
                &self.v_screen,
                &self.player_cursor,
                app_ctx,
                game_ctx,
                &self.context,
            );
            self.heroes.update(
                &self.v_screen,
                &mut self.enemies,
                &mut self.map,
                &mut self.deck,
                app_ctx,
                game_ctx,
            );
            self.enemies
                .update(&self.v_screen, &mut self.heroes, app_ctx, game_ctx);
            self.deck
                .update(&mut self.heroes, &mut self.player, app_ctx, game_ctx);
            self.tracker
                .update(&mut self.heroes, &mut self.enemies, game_ctx);
            self.events.update(&self.enemies, &self.v_screen, app_ctx);

            self.player_cursor.update(
                &self.v_screen,
                &mut self.player,
                &self.heroes,
                &self.enemies,
                &mut self.map,
                &mut self.context,
                &mut self.events,
                app_ctx,
                game_ctx,
            );
        } else {
            self.main_menu.update(
                &self.v_screen,
                &mut self.heroes,
                &mut self.deck,
                &mut self.events,
                &mut self.context,
                app_ctx,
                game_ctx,
            );
        }
    }
}
