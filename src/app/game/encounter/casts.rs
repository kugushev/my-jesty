use crate::app::app_context::AppContext;
use crate::app::common::cooldown::Cooldown;
use crate::app::common::position::Position;
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::core::attack::attacker::Attackable;
use crate::app::game::core::character::character_stats::CharacterStatsSnapshot;
use crate::app::game::core::character::Character;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::skills::conjuration::Conjuration;
use crate::app::game::core::skills::hero_skill::{
    HeroSkillActionResult, HeroSkillActionResultEffect,
};
use crate::app::game::core::skills::skill_distance::SkillDistance;
use crate::app::game::core::skills::skill_effect_impact::{
    SkillEffectImpact, SkillEffectImpactTarget,
};
use crate::app::game::core::skills::skill_effect_value::SkillEffectValue;
use crate::app::game::core::skills::skill_target::SkillTarget;
use crate::app::game::encounter::casts::skill_to_cast::SkillToCast;
use crate::app::game::encounter::constants::{UI_HEROES_FOOTER_HEIGHT, UI_MAGIC_FOOTER_HEIGHT};
use crate::app::game::encounter::cursor::PlayerCursor;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::encounter::map::Map;
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::rc::Rc;
use alloc::string::ToString;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::cell::RefCell;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt};
use CastError::*;
use crate::app::game::core::level::Level;

pub mod skill_to_cast;

pub struct Casts {
    current_skill: Rc<RefCell<SkillToCast>>,
    mana: f32,
    footer_bitmap: Rc<Bitmap<bitmap::api::Cache>>,
    deferred_skill: Option<DeferredSkill>,
    error_message: Option<CastErrorImpl>,
}

struct DeferredSkill(HeroSkillActionResult, HeroID);

const CAST_COST: f32 = 1.0;

impl Casts {
    pub fn new(level: Level) -> Self {
        let footer =
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperClipped")
                .expect("papyrusPaperClipped");

        Self {
            current_skill: Rc::new(RefCell::new(SkillToCast::Conjuration(
                Conjuration::hp_potion(),
            ))),
            mana: level.value() as f32,
            footer_bitmap: Rc::new(footer),
            deferred_skill: None,
            error_message: None,
        }
    }

    pub fn set_current_skill(&mut self, skill: SkillToCast) {
        self.current_skill.replace(skill);
    }

    pub(crate) fn defer_execution(&mut self, action_result: HeroSkillActionResult, sender: HeroID) {
        self.deferred_skill = Some(DeferredSkill(action_result, sender));
    }

    pub(crate) fn update(
        &mut self,
        player_cursor: &PlayerCursor,
        heroes: &mut Heroes,
        enemies: &mut Enemies,
        map: &mut Map,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext,
    ) {
        self.handle_deferred(player_cursor, heroes, enemies, map, app_ctx, enc_ctx);
        self.handle_income(app_ctx);
        self.clear_error_message(app_ctx);
        self.handle_b(player_cursor, heroes, enemies, map, app_ctx, enc_ctx);
        self.draw_ui(app_ctx);
    }

    fn handle_deferred(
        &mut self,
        cursor: &PlayerCursor,
        heroes: &mut Heroes,
        enemies: &mut Enemies,
        _map: &mut Map,
        app_ctx: &mut AppContext,
        enc_ctx: &mut EncounterContext,
    ) {
        if self.deferred_skill.is_none() {
            return;
        }

        self.mana -= CAST_COST;

        println!("Casting deferred");

        let DeferredSkill(skill_result, sender_id) =
            self.deferred_skill.take().expect("deferredSkill");

        let sender = if let Some(sender) = heroes.find_mut(sender_id) {
            sender
        } else {
            println!("Unable for find sender {sender_id:?}");
            return;
        };

        let sender_stats = sender.character().stats_snapshot();
        sender.skills_cooldown_mut().reset();

        for result_effect in skill_result.effects {
            let targets = find_targets(cursor, heroes, enemies, app_ctx, sender_id, &result_effect);
            println!("Found targets {}", targets.len());
            apply_effect(&result_effect.value, targets, sender_stats, enc_ctx);
        }
    }

    fn handle_income(&mut self, app_ctx: &mut AppContext) {
        const INCOME: f32 = 0.1;
        self.mana += app_ctx.delta_time() * INCOME;
    }

    fn clear_error_message(&mut self, app_ctx: &mut AppContext) {
        if let Some(error_message) = &mut self.error_message {
            let cooldown = &mut error_message.1;
            cooldown.update(app_ctx);
            if cooldown.is_over() {
                self.error_message = None;
            }
        }
    }

    fn handle_b(
        &mut self,
        player_cursor: &PlayerCursor,
        heroes: &Heroes,
        enemies: &mut Enemies,
        map: &mut Map,
        app_ctx: &mut AppContext,
        enc_ctx: &mut EncounterContext,
    ) {
        if app_ctx.buttons_tracker().b().pressed_this_frame() {
            if self.mana < CAST_COST {
                return;
            }

            match &*self.current_skill.borrow() {
                SkillToCast::Conjuration(_) => {
                    // todo: support different conjurations
                    self.mana -= CAST_COST;
                    map.mana_drops_mut().drop(player_cursor.position())
                }
                SkillToCast::HeroSkill(skill, hero_id) => {
                    // check if the hero is alive
                    let hero = if let Some(hero) = heroes.find(*hero_id) {
                        if hero.character().state().is_dying() {
                            self.error_message = Some(CastErrorImpl::new(DeadHero(*hero_id)));
                            return;
                        }
                        hero
                    } else {
                        println!("Error: Unable to find hero with id {:?}", hero_id);
                        return;
                    };

                    let cd = hero.skills_cooldown();
                    if !cd.is_over() {
                        self.error_message = Some(CastErrorImpl::new(SkillOnCd(cd.left())));
                        return;
                    }

                    // check if the target under cursor is valid
                    let hit_test_success = match skill.target {
                        SkillTarget::Hero => true,
                        SkillTarget::Enemy => player_cursor.hit_test_enemies(enemies).is_some(),
                        SkillTarget::Ally => player_cursor.hit_test_heroes(heroes).is_some(),
                        SkillTarget::Point => true,
                    };
                    if !hit_test_success {
                        self.error_message = Some(CastErrorImpl::new(WrongTarget(skill.target)));
                        return;
                    }

                    // distance check
                    let distance = hero
                        .character()
                        .position()
                        .best_distance(player_cursor.position());
                    if distance > skill.distance.as_f32() {
                        self.error_message =
                            Some(CastErrorImpl::new(TargetIsOutOfRange(skill.distance)));
                        return;
                    }

                    enc_ctx.open_menu(MainMenuIntent::Cast(skill.clone(), *hero_id));
                }
            }
        }
    }

    fn draw_ui(&mut self, app_ctx: &mut AppContext) {
        let casts = self.mana as i32;
        let progress = self.mana - casts as f32;
        let footer = self.footer_bitmap.clone();
        let current_skill = self.current_skill.clone();
        let error_message = self.error_message.clone();
        app_ctx.gfx().defer(move |gfx| {
            const WIDTH: i32 = SCREEN_WIDTH_I32;
            const HEIGHT: i32 = UI_MAGIC_FOOTER_HEIGHT;
            const Y: i32 = SCREEN_HEIGHT_I32 - HEIGHT - UI_HEROES_FOOTER_HEIGHT;

            gfx.draw(footer.as_ref(), 0, Y, BitmapFlip::Unflipped);

            let progress_x = WIDTH as f32 * progress;
            const HP_BAR_WIDTH: i32 = 1;
            let progress_y = Y + HEIGHT - HP_BAR_WIDTH;
            gfx.draw_line(
                0,
                progress_y,
                progress_x as i32,
                progress_y,
                HP_BAR_WIDTH,
                Color::BLACK.into(),
            );

            let current_skill = current_skill.borrow();

            let mana_ui = if let Some(error_message) = error_message {
                match error_message.0 {
                    DeadHero(hero) => {
                        format!("Unable to cast, hero {} is dead!", hero.name())
                    }
                    WrongTarget(target) => {
                        format!("Wrong target, expected: {target:?}")
                    }
                    TargetIsOutOfRange(distance) => {
                        format!("Too far from caster, expected: {distance}")
                    }
                    SkillOnCd(left) => {
                        format!("Skill on cooldown, {}s left", left as i32)
                    }
                }
            } else {
                format!("Ⓑ: Cast '{}' [{}]", current_skill.name(), casts)
            };
            gfx.draw_text(mana_ui, 64, Y + 20).fine();
        });
    }
}

fn apply_effect(
    effect: &SkillEffectValue,
    targets: Vec<&mut Character>,
    sender_stats: CharacterStatsSnapshot,
    enc_ctx: &mut EncounterContext,
) {
    for target in targets {
        match effect {
            SkillEffectValue::SmallDamage => {
                let damage = sender_stats.level.value() * 5;
                target.state_mut().apply_direct_damage(damage as i32);
                enc_ctx.log(format!("Cast damages {}: {}", target.class(), damage));
            }
            SkillEffectValue::MediumDamage => {
                let damage = sender_stats.level.value() * 20;
                target.state_mut().apply_direct_damage(damage as i32);
                enc_ctx.log(format!("Cast damages {}: {}", target.class(), damage));
            }
            SkillEffectValue::CriticalDamage => {
                let damage = sender_stats.level.value() * 100;
                target.state_mut().apply_direct_damage(damage as i32);
                enc_ctx.log(format!("Cast damages {}: {}", target.class(), damage));
            }
            SkillEffectValue::SmallHeal => {
                let heal = sender_stats.level.value() * 5;
                target.state_mut().heal(heal as i32);
                enc_ctx.log(format!("Cast heals {}: {}", target.class(), heal));
            }
        }
    }
}

fn find_targets<'a>(
    cursor: &PlayerCursor,
    heroes: &'a mut Heroes,
    enemies: &'a mut Enemies,
    _app_ctx: &mut AppContext,
    sender_id: HeroID,
    result_effect: &HeroSkillActionResultEffect,
) -> Vec<&'a mut Character> {
    let mut targets = vec![];

    match result_effect.impact {
        SkillEffectImpact::SenderHimself => {
            if let Some(sender) = heroes.find_mut(sender_id) {
                targets.push(sender.character_mut());
            }
        }
        SkillEffectImpact::First(target) => {
            let characters = get_characters(target, heroes, enemies);
            let first = find_nearest(cursor.position(), characters);
            if let Some(character) = first {
                targets.push(character);
            }
        }
        SkillEffectImpact::AOE(target, radius) => {
            let characters = get_characters(target, heroes, enemies);
            let found = find_all(cursor.position(), radius.distance(), characters);
            for character in found {
                targets.push(character);
            }
        }
    }

    targets
}

fn get_characters<'a>(
    target: SkillEffectImpactTarget,
    heroes: &'a mut Heroes,
    enemies: &'a mut Enemies,
) -> Vec<&'a mut Character> {
    match target {
        SkillEffectImpactTarget::Enemy => enemies.enemies_mut().map(|e| e.character()).collect(),
        SkillEffectImpactTarget::Ally => heroes
            .heroes_mut()
            .iter_mut()
            .map(|e| e.character_mut())
            .collect(),
        SkillEffectImpactTarget::Any => {
            let enemies = enemies.enemies_mut().map(|e| e.character());
            let heroes = heroes.heroes_mut().iter_mut().map(|e| e.character_mut());
            heroes.chain(enemies).collect()
        }
    }
}

fn find_nearest(position: Position, characters: Vec<&mut Character>) -> Option<&mut Character> {
    let mut first = None;
    let mut lowest_distance = f32::MAX;
    for character in characters {
        let distance = character.position().best_distance(position);
        if distance < lowest_distance {
            lowest_distance = distance;
            first = Some(character)
        }
    }

    first
}

fn find_all(
    position: Position,
    radius: f32,
    characters: Vec<&mut Character>,
) -> Vec<&mut Character> {
    let mut result = vec![];
    for character in characters {
        let distance = character.position().best_distance(position);
        if distance <= radius {
            result.push(character);
        }
    }

    result
}

#[derive(Clone)]
enum CastError {
    DeadHero(HeroID),
    WrongTarget(SkillTarget),
    TargetIsOutOfRange(SkillDistance),
    SkillOnCd(f32),
}

#[derive(Clone)]
struct CastErrorImpl(CastError, Cooldown);

impl CastErrorImpl {
    pub fn new(error: CastError) -> Self {
        Self(error, Cooldown::not_over(3.0))
    }
}
