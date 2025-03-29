mod constants;
mod cursor;
pub mod deck;
mod enemies;
pub mod events;
mod foliages;
mod heroes;
mod main_menu;
pub mod map;
pub mod mission_context;
mod npc;
mod player;
mod tracker;

use crate::app::app_context::AppContext;
use crate::app::campaign::CampaignMission;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::v_screen::VScreen;
use crate::app::game::common::heroes_info::HeroesInfo;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::cursor::PlayerCursor;
use crate::app::game::mission::deck::Deck;
use crate::app::game::mission::enemies::Enemies;
use crate::app::game::mission::events::MissionEvents;
use crate::app::game::mission::heroes::Heroes;
use crate::app::game::mission::main_menu::MainMenu;
use crate::app::game::mission::map::Map;
use crate::app::game::mission::mission_context::MissionContext;
use crate::app::game::mission::player::Player;
use crate::app::game::mission::tracker::Tracker;
use pd::system::prelude::{SystemEvent, SystemEventExt};

pub struct Mission {
    mission: CampaignMission,
    context: MissionContext,
    player_cursor: PlayerCursor,
    v_screen: VScreen,
    map: Map,
    player: Player,
    heroes: Heroes,
    enemies: Enemies,
    main_menu: MainMenu,
    deck: Deck,
    tracker: Tracker,
    events: MissionEvents,
}

impl Mission {
    pub(super) fn new(
        campaign_mission: CampaignMission,
        heroes_info: &HeroesInfo,
        app_ctx: &mut AppContext,
    ) -> Self {
        let map_spec = MapSpec::new(campaign_mission.spec.zones.len() as i32);
        let map = Map::new(&campaign_mission, map_spec, app_ctx);
        let player_squad = Heroes::new(heroes_info, &map, app_ctx);
        let enemies = Enemies::new(&map, app_ctx);
        let events = MissionEvents::new(campaign_mission.clone(), &map, app_ctx.random());
        Self {
            context: Default::default(),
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
            mission: campaign_mission,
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
            self.map.update(&self.v_screen, app_ctx, game_ctx);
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
            self.main_menu
                .update(&mut self.heroes, &mut self.deck, &mut self.events, &mut self.context, app_ctx, game_ctx);
        }
    }
}
