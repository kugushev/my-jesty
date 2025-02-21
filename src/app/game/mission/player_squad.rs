mod hero;
pub mod hero_id;

use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::enemies::Enemies;
use crate::app::game::mission::player_squad::hero::Hero;
use crate::app::game::mission::player_squad::hero_id::HeroID;
use alloc::vec;
use alloc::vec::Vec;

pub(super) struct PlayerSquad {
    heroes: Vec<Hero>,
}

impl PlayerSquad {
    pub(super) fn new(
        map_spec: MapSpec,
        _app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) -> Self {
        let mut heroes = vec![];

        const START_Y: f32 = 100.0;

        heroes.push(Hero::new(
            HeroID::new(game_ctx),
            CharacterClass::Warrior,
            Position::new(150.0, START_Y, map_spec),
        ));
        heroes.push(Hero::new(
            HeroID::new(game_ctx),
            CharacterClass::Rogue,
            Position::new(250.0, START_Y, map_spec),
        ));

        Self { heroes }
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        enemies: &mut Enemies,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        for i in 0..self.heroes.len() {
            let (left, right) = self.heroes.split_at_mut(i);
            if let Some((hero, right)) = right.split_first_mut() {
                let others = left.iter().chain(right.iter()).collect();
                hero.update(v_screen, enemies, app_ctx, game_ctx, others)
            }
        }
    }
}
