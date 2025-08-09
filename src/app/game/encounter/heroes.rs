pub mod hero;

use crate::app::app_context::AppContext;
use crate::app::common::v_screen::{VScreen, SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::core::character::character_aggregator::CharacterAggregator;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::heroes_info::HeroesInfo;
use crate::app::game::encounter::constants::UI_HEROES_FOOTER_HEIGHT;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::heroes::hero::Hero;
use crate::app::game::encounter::map::Map;
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::vec::Vec;
use alloc::{format, vec};
use pd::graphics::color::Color;

pub(super) struct Heroes {
    heroes: Vec<Hero>,
}

impl Heroes {
    pub(super) fn new(info: &HeroesInfo, map: &Map, app_ctx: &mut AppContext) -> Self {
        let mut heroes = vec![];

        let zone = map.heroes_zone();

        for hero_info in info.heroes().values() {
            let hero = Hero::new(hero_info, zone.get_random_position(app_ctx.random()));
            heroes.push(hero);
        }

        Self { heroes }
    }

    pub fn heroes(&self) -> &[Hero] {
        self.heroes.as_slice()
    }

    pub fn heroes_mut(&mut self) -> &mut [Hero] {
        self.heroes.as_mut_slice()
    }

    pub fn find(&self, hero_id: HeroID) -> Option<&Hero> {
        self.heroes.iter().find(|h| h.id() == hero_id)
    }

    pub fn find_mut(&mut self, hero_id: HeroID) -> Option<&mut Hero> {
        self.heroes.iter_mut().find(|h| h.id() == hero_id)
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        enemies: &mut Enemies,
        map: &mut Map,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext,
    ) {
        for i in 0..self.heroes.len() {
            let (left, right) = self.heroes.split_at_mut(i);
            if let Some((hero, right)) = right.split_first_mut() {
                let others = left.iter().chain(right.iter()).collect();
                hero.update(v_screen, enemies, map, app_ctx, game_ctx, enc_ctx, others)
            }
        }

        self.draw_ui(app_ctx);
    }

    fn draw_ui(&mut self, app_ctx: &mut AppContext) {
        const WIDTH: i32 = 99;
        const HEIGHT: i32 = UI_HEROES_FOOTER_HEIGHT;
        const PADDING: i32 = 0;
        const LINE_HEIGHT: i32 = UI_HEROES_FOOTER_HEIGHT / 2;
        const Y: i32 = SCREEN_HEIGHT_I32 - HEIGHT;
        let mut x: i32 = SCREEN_WIDTH_I32 - WIDTH;
        for hero in self.heroes.iter() {
            let id = hero.id();
            let state = hero.character().state();
            let hp_left = state.hp().min(state.max_hp() as i32) as f32 / state.max_hp() as f32;
            let level = hero.character().stats().borrow().level();
            let hp_potions = hero.items().hp_potions();
            let skills_on_cd = !hero.skills_cooldown().is_ready();

            app_ctx.gfx().defer(move |gfx| {
                gfx.fill_rect(x, Y, WIDTH, HEIGHT, Color::WHITE.into());
                // draw hp
                // let hp_bar_length = (WIDTH as f32 * hp_left) as i32;
                // gfx.draw_line(x, Y, x + hp_bar_length, Y, 2, Color::BLACK.into());
                let hp_bar_length = (HEIGHT as f32 * hp_left) as i32;
                gfx.draw_line(
                    x,
                    Y + HEIGHT - hp_bar_length,
                    x,
                    Y + HEIGHT,
                    2,
                    Color::BLACK.into(),
                );

                const TEXT_PADDING_X: i32 = 4;
                const TEXT_PADDING_Y: i32 = 2;

                gfx.draw_text(id.name(), x + TEXT_PADDING_X, Y + TEXT_PADDING_Y)
                    .fine();
                let cd = if skills_on_cd { "CD" } else { "" };
                let info = format!("🌐{hp_potions} lvl{} {cd}", level.value());
                gfx.draw_text(info, x + TEXT_PADDING_X, Y + TEXT_PADDING_Y + LINE_HEIGHT)
                    .fine();
            });

            x -= WIDTH + PADDING;
        }
    }
}
