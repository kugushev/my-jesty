use crate::app::app_context::AppContext;
use crate::app::common::math_ex::VectorEx;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::attack::attack;
use crate::app::game::character::character_aggregator::CharacterAggregator;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::character::character_task::CharacterTask;
use crate::app::game::character::Character;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::enemies::Enemies;
use crate::app::game::mission::player_squad::hero::hero_ai::{Decision, HeroAI};
use alloc::vec::Vec;
use core::ops::Mul;
use hero_id::HeroID;
use micromath::vector::Vector;

mod hero_ai;
pub mod hero_id;

pub struct Hero {
    id: HeroID,
    character: Character,
    ai: HeroAI,
}

impl Hero {
    pub(super) fn new(id: HeroID, class: CharacterClass, start_position: Position) -> Self {
        let character = Character::new(class, start_position);
        Self {
            id,
            character,
            ai: Default::default(),
        }
    }

    pub fn character(&self) -> &Character {
        &self.character
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        enemies: &mut Enemies,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        others: Vec<&Hero>,
    ) {
        let decision = self.ai.think(
            &mut self.character,
            others,
            v_screen,
            enemies,
            app_ctx,
            game_ctx,
        );

        match decision {
            Decision::Nothing => {}
            Decision::Attack { target, kind, .. } => {
                attack(self, target, kind);
            }
            Decision::Move { target, running } => {
                self.character
                    .set_task(CharacterTask::MoveTo { target, running });
            }
        }

        self.character.update(v_screen, app_ctx, game_ctx);
    }
}

impl CharacterAggregator for Hero {
    fn character(&self) -> &Character {
        &self.character
    }

    fn character_mut(&mut self) -> &mut Character {
        &mut self.character
    }
}
