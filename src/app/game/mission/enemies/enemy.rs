mod enemy_ai;

use crate::app::app_context::AppContext;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::common::attack::attack;
use crate::app::game::common::character::character_aggregator::CharacterAggregator;
use crate::app::game::common::character::character_class::CharacterClass;
use crate::app::game::common::character::character_stats::CharacterStats;
use crate::app::game::common::character::character_task::CharacterTask;
use crate::app::game::common::character::Character;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::enemies::enemy::enemy_ai::{Decision, EnemyAI};
use crate::app::game::mission::heroes::Heroes;
use crate::app::game::mission::npc::{Npc, NpcBound};
use micromath::vector::Vector;

pub struct Enemy {
    character: Character,
    bound: NpcBound,
    ai: EnemyAI,
}

impl Enemy {
    pub(super) fn new(class: CharacterClass, start_position: Position, bound: NpcBound) -> Self {
        let stats = CharacterStats::new(class);
        let character = Character::new(class, start_position, stats);
        Self {
            character,
            bound,
            ai: Default::default(),
        }
    }

    pub fn character(&mut self) -> &mut Character {
        &mut self.character
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        player_squad: &mut Heroes,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        self.ai.update(app_ctx, game_ctx);

        let decision = self.ai.think(
            self.bound,
            &self.character,
            v_screen,
            player_squad,
            app_ctx,
            game_ctx,
        );
        match decision {
            Decision::Nothing => {}
            Decision::Attack { target, kind, .. } => {
                attack(self, target, kind, app_ctx.random());
            }
            Decision::Move { target, running } => {
                self.character
                    .set_task(CharacterTask::MoveTo { target, running });
            }
        }

        self.character.update(v_screen, app_ctx, game_ctx);
    }
}

impl Npc for Enemy {
    fn bound(&self) -> NpcBound {
        self.bound
    }
}

impl CharacterAggregator for Enemy {
    fn character(&self) -> &Character {
        &self.character
    }

    fn character_mut(&mut self) -> &mut Character {
        &mut self.character
    }
}
