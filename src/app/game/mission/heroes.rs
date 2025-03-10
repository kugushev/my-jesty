pub mod hero;

use crate::app::app_context::AppContext;
use crate::app::common::v_screen::VScreen;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::deck::Deck;
use crate::app::game::mission::enemies::Enemies;
use crate::app::game::mission::heroes::hero::Hero;
use crate::app::game::mission::map::Map;
use alloc::vec;
use alloc::vec::Vec;
use hero::hero_id::HeroID;

pub(super) struct Heroes {
    heroes: Vec<Hero>,
}

impl Heroes {
    pub(super) fn new(map: &Map, app_ctx: &mut AppContext, _game_ctx: &mut GameContext) -> Self {
        let mut heroes = vec![];

        let zone = map.heroes_zone();

        heroes.push(Hero::new(
            HeroID::new("Warrior"),
            CharacterClass::Warrior,
            zone.get_random_position(app_ctx.random()),
        ));
        heroes.push(Hero::new(
            HeroID::new("Rogue"),
            CharacterClass::Rogue,
            zone.get_random_position(app_ctx.random()),
        ));
        heroes.push(Hero::new(
            HeroID::new("Mage"),
            CharacterClass::Mage,
            zone.get_random_position(app_ctx.random()),
        ));
        heroes.push(Hero::new(
            HeroID::new("Militia"),
            CharacterClass::Militia,
            zone.get_random_position(app_ctx.random()),
        ));

        Self { heroes }
    }

    pub fn heroes_mut(&mut self) -> &mut [Hero] {
        self.heroes.as_mut_slice()
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        enemies: &mut Enemies,
        map: &mut Map,
        deck: &mut Deck,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        for i in 0..self.heroes.len() {
            let (left, right) = self.heroes.split_at_mut(i);
            if let Some((hero, right)) = right.split_first_mut() {
                let others = left.iter().chain(right.iter()).collect();
                hero.update(v_screen, enemies, map, deck, app_ctx, game_ctx, others)
            }
        }
    }
}
