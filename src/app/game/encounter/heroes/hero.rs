use crate::app::app_context::AppContext;
use crate::app::common::cooldown::Cooldown;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::core::attack::attack;
use crate::app::game::core::attack::attacker::Attackable;
use crate::app::game::core::character::character_aggregator::CharacterAggregator;
use crate::app::game::core::character::character_task::CharacterTask;
use crate::app::game::core::character::Character;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::heroes_info::hero_info::HeroInfo;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::heroes::hero::hero_ai::{Decision, HeroAI};
use crate::app::game::encounter::heroes::hero::hero_exp::HeroExp;
use crate::app::game::encounter::heroes::hero::hero_items::HeroItems;
use crate::app::game::encounter::heroes::hero::hero_mood::HeroMood;
use crate::app::game::encounter::map::Map;
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::vec::Vec;
use core::fmt::{Display, Formatter};

mod hero_ai;
mod hero_exp;
pub mod hero_items;
mod hero_mood;

pub struct Hero {
    id: HeroID,
    character: Character,
    ai: HeroAI,
    mood: HeroMood,
    exp: HeroExp,
    items: HeroItems,
    skills_cooldown: Cooldown,
}

const HEAL_DISTANCE: f32 = 10.0;

impl Hero {
    pub(super) fn new(info: &HeroInfo, start_position: Position) -> Self {
        let character = Character::new(info.class(), start_position, info.stats_rc());
        Self {
            id: info.id(),
            character,
            ai: Default::default(),
            mood: HeroMood::Normal,
            exp: HeroExp::default(),
            items: Default::default(),
            skills_cooldown: Cooldown::ready(30.0),
        }
    }

    pub fn id(&self) -> HeroID {
        self.id
    }

    pub fn character(&self) -> &Character {
        &self.character
    }

    pub fn character_mut(&mut self) -> &mut Character {
        &mut self.character
    }

    pub fn exp(&self) -> &HeroExp {
        &self.exp
    }

    pub fn items(&self) -> &HeroItems {
        &self.items
    }

    pub fn skills_cooldown(&self) -> &Cooldown {
        &self.skills_cooldown
    }

    pub fn skills_cooldown_mut(&mut self) -> &mut Cooldown {
        &mut self.skills_cooldown
    }

    pub fn items_mut(&mut self) -> &mut HeroItems {
        &mut self.items
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        enemies: &mut Enemies,
        map: &mut Map,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext,
        others: Vec<&Hero>,
    ) {
        self.items.update(&mut self.character, app_ctx, game_ctx);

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
                attack(self, target, kind, app_ctx.random(), enc_ctx);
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
            Decision::Collect { target } => {
                map.mana_drops_mut().collect(target);
                self.items.add_hp_potion();
                HeroMood::Normal
            }
        };

        self.skills_cooldown.update(app_ctx);
        self.handle_dead_status(app_ctx, others);
        self.character.update(v_screen, app_ctx, game_ctx);
        self.draw_mood(v_screen, app_ctx);
        self.handle_exp(app_ctx, enc_ctx);
    }

    fn handle_dead_status(&mut self, app_ctx: &mut AppContext, others: Vec<&Hero>) {
        if self.character.state().is_dead() {
            self.mood = HeroMood::Bad;
            let my_position = self.character.position();
            for other in others {
                if !my_position.is_in_reach(other.position()) {
                    continue;
                }

                if other.character.state().is_dead() {
                    continue;
                }

                if other.character.position().best_distance(my_position) <= HEAL_DISTANCE {
                    let resurrected = self.character.state_mut().resurrecting(app_ctx);
                    if resurrected {
                        self.exp.unfreeze();
                    }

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

    fn handle_exp(&mut self, app_ctx: &mut AppContext, enc_ctx: &mut EncounterContext) {
        // consider getting downed as getting experience
        if self.character.state().is_dead() {
            let stats = self.character.stats();
            self.exp
                .gain_exp(stats.borrow_mut(), app_ctx.random(), self.id, enc_ctx);
            self.exp.freeze();
        }
    }
}

impl Display for Hero {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.id.name())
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
