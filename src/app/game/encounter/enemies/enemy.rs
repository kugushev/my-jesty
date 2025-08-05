mod enemy_ai;

use crate::app::app_context::AppContext;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::core::attack::attack;
use crate::app::game::core::character::character_aggregator::CharacterAggregator;
use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::core::character::character_stats::CharacterStats;
use crate::app::game::core::character::character_task::CharacterTask;
use crate::app::game::core::character::Character;
use crate::app::game::core::level::Level;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::enemy::enemy_ai::{Decision, EnemyAI};
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::npc::{Npc, NpcBound};
use crate::app::game::game_context::GameContext;
use crate::utils::SimpleRand;
use alloc::rc::Rc;
use core::cell::RefCell;
use core::fmt::{Display, Formatter};

pub struct Enemy {
    character: Character,
    bound: NpcBound,
    ai: EnemyAI,
}

impl Enemy {
    pub(super) fn new(
        class: CharacterClass,
        start_position: Position,
        bound: NpcBound,
        level: Level,
        random: &mut SimpleRand,
    ) -> Self {
        let stats = CharacterStats::new(class, random, level);
        let character = Character::new(class, start_position, Rc::new(RefCell::new(stats)));
        Self {
            character,
            bound,
            ai: Default::default(),
        }
    }

    pub fn character(&self) -> &Character {
        &self.character
    }

    pub fn character_mut(&mut self) -> &mut Character {
        &mut self.character
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        player_squad: &mut Heroes,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext,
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
                attack(self, target, kind, app_ctx.random(), enc_ctx);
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

impl Display for Enemy {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        self.character.class().fmt(f)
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
