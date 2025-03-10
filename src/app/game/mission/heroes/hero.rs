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
use crate::app::game::mission::heroes::hero::hero_ai::{Decision, HeroAI};
use crate::app::game::mission::heroes::hero::hero_mood::HeroMood;
use crate::utils::ThatIsFine;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::ops::Mul;
use hero_id::HeroID;
use micromath::vector::Vector;
use crate::app::game::mission::map::Map;

mod hero_ai;
pub mod hero_id;
mod hero_mood;

pub struct Hero {
    id: HeroID,
    character: Character,
    ai: HeroAI,
    mood: HeroMood,
}

const HEAL_DISTANCE: f32 = 10.0;

impl Hero {
    pub(super) fn new(id: HeroID, class: CharacterClass, start_position: Position) -> Self {
        let character = Character::new(class, start_position);
        Self {
            id,
            character,
            ai: Default::default(),
            mood: HeroMood::Normal,
        }
    }

    pub fn character(&self) -> &Character {
        &self.character
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        enemies: &mut Enemies,
        map: &mut Map,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        others: Vec<&Hero>,
    ) {
        self.ai.update(app_ctx, game_ctx);

        let decision = self.ai.think(
            &mut self.character,
            &others,
            enemies,
            map,
            app_ctx,
            game_ctx,
        );

        self.mood = match decision {
            Decision::Nothing => self.mood,
            Decision::Attack { target, kind, .. } => {
                attack(self, target, kind);
                HeroMood::Normal
            }
            Decision::Move {
                target,
                running,
                mood,
            } => {
                self.character
                    .set_task(CharacterTask::MoveTo { target, running });
                mood
            }
        };

        self.handle_dead_status(app_ctx, others);
        self.character.update(v_screen, app_ctx, game_ctx);
        self.draw_mood(v_screen, app_ctx);
    }

    fn handle_dead_status(&mut self, app_ctx: &mut AppContext, others: Vec<&Hero>) {
        if self.character.state().is_dead() {
            self.mood = HeroMood::Bad;
            let my_point = self.character.position().vec();
            for other in others {
                if other.character.position().vec().distance(my_point) <= HEAL_DISTANCE {
                    self.character.state_mut().resurrect(app_ctx);
                    self.mood = HeroMood::Better;
                }
            }
        }
    }

    fn draw_mood(&mut self, v_screen: &VScreen, app_ctx: &mut AppContext) {
        if matches!(self.mood, HeroMood::Normal) {
            return;
        }

        let mut text_position = self.character.position();
        text_position.change(text_position.x(), text_position.y());

        let s_y = v_screen.map_y_to_screen(text_position.y() - 64.0);
        if let Some(screen_y) = s_y {
            let mood = self.mood;
            app_ctx.gfx().defer(move |gfx| {
                gfx.draw_text(
                    mood.as_emoji(),
                    text_position.x() as i32 - 10,
                    screen_y as i32,
                )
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
