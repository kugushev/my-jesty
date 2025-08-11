pub mod constants;
mod cursor;
mod drops;
pub mod encounter_context;
mod enemies;
mod event_qte;
pub mod events_view;
mod foliages;
pub mod heroes;
mod main_menu;
pub mod map;
mod npc;
pub mod pause_screen;
mod player;
mod popups;
mod spells;
mod tracker;

use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::VScreen;
use crate::app::game::core::level::Level;
use crate::app::game::encounter::cursor::PlayerCursor;
use crate::app::game::encounter::drops::Drops;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::event_qte::EventsQte;
use crate::app::game::encounter::events_view::EventsView;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::MainMenu;
use crate::app::game::encounter::map::Map;
use crate::app::game::encounter::pause_screen::PauseScreen;
use crate::app::game::encounter::player::Player;
use crate::app::game::encounter::popups::Popups;
use crate::app::game::encounter::spells::spells_state::SpellsState;
use crate::app::game::encounter::spells::Spells;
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
    pause: PauseScreen,
    tracker: Tracker,
    events: EventsView,
    qte: EventsQte,
    spells: Spells,
    drops: Drops,
    popups: Popups,
}

impl Encounter {
    pub(super) fn new(level: Level, app_ctx: &mut AppContext, game_ctx: &mut GameContext) -> Self {
        let current_mission = game_ctx.missions_tracker().current();
        let locations = current_mission.locations().clone();
        let has_events = current_mission.has_events();
        let spells = SpellsState::new(level, game_ctx);
        let initial_spells = spells.get_initial_spells();
        let context = EncounterContext::new(locations, spells);
        let map_spec = MapSpec::new(context.locations().len() as i32, level);
        let map = Map::new(&context, map_spec, app_ctx);
        let events = EventsView::new(&map, has_events);
        let enemies = Enemies::new(&map, app_ctx, &context);
        let player_squad = Heroes::new(game_ctx.heroes(), &map, app_ctx);
        let qte = EventsQte::new(&map);
        Self {
            context,
            player_cursor: PlayerCursor::new(map_spec),
            v_screen: VScreen::new(map_spec),
            map,
            player: Default::default(),
            heroes: player_squad,
            enemies,
            main_menu: MainMenu::None,
            pause: PauseScreen::default(),
            tracker: Tracker::default(),
            events,
            qte,
            spells: Spells::new(initial_spells),
            drops: Drops::default(),
            popups: Popups::default(),
        }
    }

    pub(super) fn on_event(
        &mut self,
        _event: SystemEvent,
        _app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) {
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        if let Some(menu) = self.context.take_main_menu_intent() {
            self.main_menu
                .switch(menu, app_ctx, game_ctx, &self.context);
        }

        if matches!(self.main_menu, MainMenu::None) {
            self.v_screen.update();
            self.player.update(
                &mut self.map,
                &self.player_cursor,
                &self.v_screen,
                app_ctx,
                game_ctx,
                &mut self.context,
            );
            self.map.update(
                &self.v_screen,
                &self.player_cursor,
                app_ctx,
                game_ctx,
                &self.context,
            );
            self.drops.update(&self.v_screen, app_ctx, game_ctx);
            self.heroes.update(
                &self.v_screen,
                &mut self.enemies,
                &mut self.map,
                app_ctx,
                game_ctx,
                &mut self.context,
            );
            self.enemies.update(
                &self.v_screen,
                &mut self.heroes,
                &mut self.drops,
                &mut self.qte,
                app_ctx,
                game_ctx,
                &mut self.context,
            );
            self.pause.update(&mut self.context);
            self.tracker
                .update(&mut self.heroes, &mut self.enemies, game_ctx);
            self.events.update(&self.enemies, &self.v_screen, app_ctx);
            self.qte.update(&self.enemies, &self.v_screen, app_ctx);

            self.player_cursor.update(
                &self.v_screen,
                &self.heroes,
                &self.enemies,
                &mut self.events,
                app_ctx,
                game_ctx,
                &mut self.context,
            );

            self.spells.update(
                &self.player_cursor,
                &mut self.heroes,
                &mut self.enemies,
                &mut self.map,
                &self.events,
                &mut self.qte,
                &mut self.drops,
                app_ctx,
                game_ctx,
                &mut self.context,
            );

            self.popups
                .update(&self.v_screen, app_ctx, &mut self.context);
        } else {
            self.main_menu.update(
                &self.v_screen,
                &mut self.heroes,
                &mut self.enemies,
                &mut self.events,
                &mut self.qte,
                &mut self.spells,
                app_ctx,
                game_ctx,
                &mut self.context,
            );
        }
    }
}
