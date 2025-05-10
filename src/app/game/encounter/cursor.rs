use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::position::Position;
use crate::app::common::v_screen::{VScreen, SCREEN_HEIGHT_I32, SCREEN_WIDTH_CLIPPED_I32, SCREEN_WIDTH_I32};
use crate::app::game::core::attack::attacker::Attackable;
use crate::app::game::core::character::character_aggregator::CharacterAggregator;
use crate::app::game::encounter::constants::UI_FOOTER_HEIGHT;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::events_view::EventsView;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::encounter::map::zone::zone_id::ZoneId;
use crate::app::game::encounter::map::Map;
use crate::app::game::encounter::player::Player;
use crate::app::game::game_context::GameContext;
use micromath::vector::Vector;
use pd::graphics::color::Color;

pub(super) struct PlayerCursor {
    x: i32,
    y: i32,
    position: Position,
}

const CURSOR_SIZE: i32 = 16;
const CURSOR_SIZE_F32: f32 = CURSOR_SIZE as f32;

impl PlayerCursor {
    pub fn new(map_spec: MapSpec) -> Self {
        let x = SCREEN_WIDTH_CLIPPED_I32 / 2;
        let y = SCREEN_HEIGHT_I32 / 2;
        Self {
            x,
            y,
            position: Position::new(x as f32, y as f32, map_spec),
        }
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn zone_under(&self) -> ZoneId {
        let cursor_position = self.position();
        cursor_position.map_spec().get_zone_id(cursor_position.y())
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        player: &mut Player,
        heroes: &Heroes,
        enemies: &Enemies,
        map: &mut Map,
        enc_ctx: &mut EncounterContext,
        events: &mut EventsView,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        self.handle_arrows_input(app_ctx);
        self.clip();
        self.update_position(v_screen);
        self.draw(app_ctx);

        self.handle_a(heroes, enemies, enc_ctx, events, app_ctx, game_ctx);
        self.handle_b(player, map, app_ctx);
    }

    fn handle_arrows_input(&mut self, app_ctx: &mut AppContext) {
        let buttons = app_ctx.buttons_tracker();
        if buttons.up().pressed_this_frame() {
            self.y -= CURSOR_SIZE;
        }
        if buttons.down().pressed_this_frame() {
            self.y += CURSOR_SIZE;
        }
        if buttons.right().pressed_this_frame() {
            self.x += CURSOR_SIZE;
        }
        if buttons.left().pressed_this_frame() {
            self.x -= CURSOR_SIZE;
        }
    }

    fn handle_a(
        &mut self,
        heroes: &Heroes,
        enemies: &Enemies,
        enc_ctx: &mut EncounterContext,
        events: &mut EventsView,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        if app_ctx.buttons_tracker().a().pressed_this_frame() {
            for (position, zone) in events.visible_events() {
                if self.hit_test(position) {
                    let event = game_ctx
                        .missions_tracker()
                        .current()
                        .get_random_event(app_ctx.random());
                    if let Some(event) = event {
                        enc_ctx.open_menu(MainMenuIntent::Event(event.clone(), zone));
                        return;
                    }
                }
            }

            for hero in heroes.heroes() {
                if self.hit_test(hero.position()) {
                    enc_ctx.open_menu(MainMenuIntent::HeroInfo(
                        hero.id(),
                        hero.character().state().snapshot(),
                        hero.character().stats_snapshot(),
                    ));
                    return;
                }
            }

            for enemy in enemies.enemies() {
                if self.hit_test(enemy.position()) {
                    enc_ctx.open_menu(MainMenuIntent::EnemyInfo(
                        enemy.character().state().snapshot(),
                        enemy.character().stats_snapshot(),
                    ));
                    return;
                }
            }

            // open zone info
            let zone_id = self.zone_under();
            let location_name = enc_ctx
                .locations()
                .locations
                .get(zone_id.location_idx() as usize);
            if let Some(location) = location_name {
                enc_ctx.open_menu(MainMenuIntent::ZoneInfo(zone_id, location.clone()));
            } else {
                println!("Unable to find location for zone {:?}", zone_id)
            }
        }
    }

    fn hit_test(&self, position: Position) -> bool {
        let distance = position.vec().distance(self.position.vec());
        distance <= CURSOR_SIZE_F32
    }

    fn handle_b(&mut self, player: &mut Player, map: &mut Map, app_ctx: &mut AppContext) {
        const MANA_DROP_COST: i32 = 1;
        if app_ctx.buttons_tracker().b().pressed_this_frame() && player.mana() >= MANA_DROP_COST {
            player.consume_mana(MANA_DROP_COST);
            map.mana_drops_mut().drop(self.position)
        }
    }

    fn clip(&mut self) {
        if self.x > SCREEN_WIDTH_CLIPPED_I32 {
            self.x = SCREEN_WIDTH_CLIPPED_I32;
        } else if self.x < 0 {
            self.x = 0;
        }

        const CLIP_Y: i32 = SCREEN_HEIGHT_I32 - UI_FOOTER_HEIGHT;
        if self.y > CLIP_Y {
            self.y = CLIP_Y;
        } else if self.y < 0 {
            self.y = 0;
        }
    }

    fn update_position(&mut self, v_screen: &VScreen) {
        let y = v_screen.screen_y_to_map(self.y);
        self.position = Position::new(self.x as f32, y, v_screen.map_spec());
    }

    fn draw(&mut self, app_ctx: &mut AppContext) {
        let (x, y) = (self.x, self.y);
        app_ctx.gfx().defer(move |gfx| {
            let color = Color::BLACK.into();
            gfx.draw_ellipse(
                x - CURSOR_SIZE / 2,
                y - CURSOR_SIZE / 2,
                CURSOR_SIZE,
                CURSOR_SIZE,
                1,
                0.0,
                0.0,
                color,
            );

            let white_size = CURSOR_SIZE - 2;
            gfx.draw_ellipse(
                x - white_size / 2,
                y - white_size / 2,
                white_size,
                white_size,
                white_size,
                0.0,
                0.0,
                Color::WHITE.into(),
            );

            let mid_size = CURSOR_SIZE / 4;
            gfx.draw_ellipse(
                x - mid_size / 2,
                y - mid_size / 2,
                mid_size,
                mid_size,
                mid_size,
                0.0,
                0.0,
                color,
            );
        });
    }
}
