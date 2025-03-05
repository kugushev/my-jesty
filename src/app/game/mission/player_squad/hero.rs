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
use crate::utils::ThatIsFine;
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
        self.ai.update(app_ctx, game_ctx);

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

        self.draw_mood(v_screen, app_ctx);
    }

    fn draw_mood(&mut self, v_screen: &VScreen, app_ctx: &mut AppContext) {
        let state = self.character.state();
        let hp_left = state.hp() as f32 / state.max_hp() as f32;
        let mood = match hp_left {
            0.8.. => "😎",
            0.5..0.8 => "😃",
            0.3..0.5 => "😬",
            ..0.3 => "👎",
            _ => "😺",
        };

        let mut text_position = self.character.position();
        text_position.change(text_position.x(), text_position.y());
        let s_y = v_screen.map_y(text_position.y() - 64.0);
        if let Some(screen_y) = s_y {
            app_ctx.gfx().defer(move |gfx| {
                gfx.draw_text(mood, text_position.x() as i32 - 10, screen_y as i32)
                    .fine();
            });
        }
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
