mod execute_presence;
mod spell_state;
pub mod spell_state_ref;
pub mod spells_state;

use crate::app::app_context::AppContext;
use crate::app::common::cooldown::Cooldown;
use crate::app::common::position::Position;
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH, SCREEN_WIDTH_I32};
use crate::app::game::core::attack::attacker::Attackable;
use crate::app::game::core::character::character_attribute::CharacterAttribute;
use crate::app::game::core::character::Character;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::magic::narrative_spell::{
    HeroSkillActionResultEffect, SpellActionResult,
};
use crate::app::game::core::magic::skill_distance::SkillDistance;
use crate::app::game::core::magic::skill_effect_impact::{
    SkillEffectImpact, SkillEffectImpactTarget,
};
use crate::app::game::core::magic::skill_effect_value::SkillEffectValue;
use crate::app::game::core::magic::spell::{Spell, SpellKind};
use crate::app::game::core::magic::spell_target::SpellTarget;
use crate::app::game::encounter::constants::{UI_HEROES_FOOTER_HEIGHT, UI_MAGIC_FOOTER_HEIGHT};
use crate::app::game::encounter::cursor::PlayerCursor;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::events_view::EventsView;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::encounter::map::Map;
use crate::app::game::encounter::spells::execute_presence::execute_presence;
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::ffi::NulError;
use alloc::rc::Rc;
use alloc::string::ToString;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::ops::DerefMut;
use micromath::F32Ext;
use pd::graphics::api::Cache;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt, Graphics};
use spell_state_ref::SpellStateRef;
use CastError::*;
use SkillEffectValue::{CriticalDamage, MediumDamage, SmallDamage, SmallHeal};
use crate::app::game::encounter::drops::Drops;
use crate::app::game::encounter::event_qte::EventsQte;

pub struct Spells {
    spell_b: SpellStateRef,
    spell_a: SpellStateRef,
    footer_bitmap: Rc<Bitmap<bitmap::api::Cache>>,
    deferred_spell: Option<DeferredSpell>,
    error_message: Option<CastErrorImpl>,
}

#[derive(Copy, Clone)]
pub enum CastsHand {
    A,
    B,
}

struct DeferredSpell(SpellActionResult, CastsHand);

const CAST_COST: f32 = 1.0;

impl Spells {
    pub fn new(initial_spells: (SpellStateRef, SpellStateRef)) -> Self {
        let footer =
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperClipped")
                .expect("papyrusPaperClipped");

        let (spell_b, spell_a) = initial_spells;

        Self {
            spell_b,
            spell_a,
            footer_bitmap: Rc::new(footer),
            deferred_spell: None,
            error_message: None,
        }
    }

    pub fn change_skill(&mut self, new: SpellStateRef, assign_hand: CastsHand) {
        match assign_hand {
            CastsHand::A => {
                self.spell_a = new;
            }
            CastsHand::B => {
                self.spell_b = new;
            }
        }
    }

    pub(crate) fn defer_execution(&mut self, action_result: SpellActionResult, hand: CastsHand) {
        self.deferred_spell = Some(DeferredSpell(action_result, hand));
    }

    pub(crate) fn update(
        &mut self,
        player_cursor: &PlayerCursor,
        heroes: &mut Heroes,
        enemies: &mut Enemies,
        map: &mut Map,
        events: &EventsView,
        qte: &mut EventsQte,
        drops: &mut Drops,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext
    ) {
        self.handle_deferred(player_cursor, heroes, enemies, map, app_ctx, enc_ctx);
        self.handle_income(app_ctx, enc_ctx);
        self.clear_error_message(app_ctx);
        self.handle_cast(
            player_cursor,
            heroes,
            enemies,
            map,
            events,
            qte,
            drops,
            app_ctx,
            game_ctx,
            enc_ctx
        );
        const Y: i32 = SCREEN_HEIGHT_I32 - UI_MAGIC_FOOTER_HEIGHT - UI_HEROES_FOOTER_HEIGHT;
        self.defer_draw_footer_ui(Y, false, app_ctx);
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
        if self.deferred_spell.is_none() {
            return;
        }

        let DeferredSpell(skill_result, hand) = self.deferred_spell.take().expect("deferredSkill");

        let spell_ref = match hand {
            CastsHand::A => self.spell_a.clone(),
            CastsHand::B => self.spell_b.clone(),
        };

        let mut spell = spell_ref.borrow_mut();
        spell.on_cast();

        for result_effect in skill_result.effects {
            let targets = find_targets(cursor, heroes, enemies, app_ctx, &result_effect);
            println!("Found targets {}", targets.len());
            apply_effect(&result_effect.value, targets, enc_ctx);
        }
    }

    fn handle_income(&mut self, app_ctx: &mut AppContext, enc_ctx: &mut EncounterContext) {
        const INCOME_RATE: f32 = 0.1;
        let income = app_ctx.delta_time() * INCOME_RATE;
        for spell in enc_ctx.spells_mut().spells() {
            spell.borrow_mut().add_mana(income);
        }
    }

    fn clear_error_message(&mut self, app_ctx: &mut AppContext) {
        if let Some(error_message) = &mut self.error_message {
            let cooldown = &mut error_message.1;
            cooldown.update(app_ctx);
            if cooldown.is_ready() {
                self.error_message = None;
            }
        }
    }

    fn handle_cast(
        &mut self,
        player_cursor: &PlayerCursor,
        heroes: &Heroes,
        enemies: &mut Enemies,
        map: &mut Map,
        events: &EventsView,
        qte: &mut EventsQte,
        drops: &mut Drops,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext,
    ) {
        // buttons hit test
        let buttons = app_ctx.buttons_tracker();
        let (spell_ref, cast_hand) = if buttons.b().pressed_this_frame() {
            (self.spell_b.clone(), CastsHand::B)
        } else if buttons.a().pressed_this_frame() {
            (self.spell_a.clone(), CastsHand::A)
        } else {
            return;
        };

        let mut spell = spell_ref.borrow_mut();

        // mana check
        if !spell.is_enough_mana() {
            self.error_message = Some(CastErrorImpl::new(NoEnoughMana));
            return;
        }

        // check if the target under cursor is valid
        let target = spell.spell().target();
        let hit_test_success = match target {
            SpellTarget::EnemyUnit => player_cursor.hit_test_enemies(enemies).is_some(),
            SpellTarget::HeroUnit => player_cursor.hit_test_heroes(heroes).is_some(),
            SpellTarget::Point => true,
        };
        if !hit_test_success {
            self.error_message = Some(CastErrorImpl::new(WrongTarget(target)));
            return;
        }

        match spell.spell().kind() {
            SpellKind::Conjuration => {
                map.mana_drops_mut().drop(player_cursor.position());
                spell.on_cast();
            }
            SpellKind::Presence => {
                // drop explicitly because later we have to borrow this spell to replenish mana
                drop(spell);
                
                execute_presence(
                    player_cursor,
                    heroes,
                    enemies,
                    events,
                    qte,
                    drops,
                    app_ctx,
                    game_ctx,
                    enc_ctx
                )
            },
            SpellKind::NarrativeSpell => {
                enc_ctx.open_menu(MainMenuIntent::Cast(spell_ref.clone(), cast_hand));
            }
        }
    }

    pub fn defer_draw_footer_ui(
        &self,
        y: i32,
        use_alternate_hints: bool,
        app_ctx: &mut AppContext,
    ) {
        let footer = self.footer_bitmap.clone();
        let spell_b = self.spell_b.clone();
        let spell_a = self.spell_a.clone();

        app_ctx.gfx().defer(move |gfx| {
            const WIDTH: i32 = SCREEN_WIDTH_I32;

            gfx.draw(footer.as_ref(), 0, y, BitmapFlip::Unflipped);

            draw_spell_b(y, spell_b, use_alternate_hints, gfx);
            draw_spell_a(y, spell_a, use_alternate_hints, gfx).fine();
        });
    }
}

// region Draw Spells

const MARGIN_X: i32 = 32;
const MARGIN_Y: i32 = 20;
const OFFSET: i32 = 1;

fn draw_spell_b(
    y: i32,
    spell_ref: SpellStateRef,
    use_alternate_hints: bool,
    gfx: &mut Graphics<Cache>,
) {
    let spell = spell_ref.borrow_mut();
    let hint = if use_alternate_hints { "⬅️" } else { "Ⓑ" };

    let spell_b_text = if spell.spell().mana_cost().is_some() {
        let casts = spell.casts();

        // draw progress
        let width = get_progress_width(casts);
        let progress_y = y + UI_MAGIC_FOOTER_HEIGHT - OFFSET;
        gfx.draw_line(
            0,
            progress_y,
            width as i32,
            progress_y,
            OFFSET,
            Color::BLACK.into(),
        );

        format!("{hint}:{}[{}]", spell.spell().name(), casts as i32)
    } else {
        format!("{hint}:{}", spell.spell().name())
    };
    gfx.draw_text(spell_b_text, MARGIN_X, y + MARGIN_Y).fine();
}

fn draw_spell_a(
    y: i32,
    spell_ref: SpellStateRef,
    use_alternate_hints: bool,
    gfx: &mut Graphics<Cache>,
) -> Result<(), NulError> {
    let spell = spell_ref.borrow_mut();
    let hint = if use_alternate_hints { "➡️" } else { "Ⓐ" };

    let text = if spell.spell().mana_cost().is_some() {
        let casts = spell.casts();

        // draw progress
        let width = get_progress_width(casts);
        let progress_y = y + UI_MAGIC_FOOTER_HEIGHT - OFFSET;
        gfx.draw_line(
            SCREEN_WIDTH_I32 - width as i32,
            progress_y,
            SCREEN_WIDTH_I32,
            progress_y,
            OFFSET,
            Color::BLACK.into(),
        );

        format!("[{}]{}:{hint}", casts as i32, spell.spell().name())
    } else {
        format!("{}:{hint}", spell.spell().name())
    };

    let width = gfx.get_text_width(&text, None, 0)?;
    let x = SCREEN_WIDTH_I32 - width - MARGIN_X;
    gfx.draw_text(text, x, y + MARGIN_Y).fine();

    Ok(())
}

fn get_progress_width(casts: f32) -> f32 {
    let floor = casts.floor();
    let progress = casts - floor;
    const MAX_WIDTH: f32 = SCREEN_WIDTH / 2.0;
    MAX_WIDTH * progress
}

// endregion Draw Spells

fn apply_effect(
    effect: &SkillEffectValue,
    targets: Vec<&mut Character>,
    enc_ctx: &mut EncounterContext,
) {
    // todo: deal with damage

    for target in targets {
        let target_wis = target
            .stats()
            .borrow()
            .get_attribute(CharacterAttribute::WIS);

        let is_damage = match effect {
            SmallDamage | MediumDamage | CriticalDamage => true,
            SmallHeal => false,
        };

        if is_damage {
            let base_damage = match effect {
                SmallDamage => 10,
                MediumDamage => 30,
                CriticalDamage => 100,
                SmallHeal => {
                    println!("ERROR: Unexpected non damage on apply damage");
                    0
                }
            };

            let (damage, msg) = match target_wis {
                0 => (base_damage, format!("{}", base_damage)),
                1.. => {
                    let dmg = base_damage / (target_wis + 1);
                    (
                        base_damage,
                        format!(
                            "{} (reduced from {} due to target WIS {})",
                            dmg, base_damage, target_wis
                        ),
                    )
                }
                ..0 => {
                    let dmg = base_damage * (-target_wis + 1);
                    (
                        base_damage,
                        format!(
                            "{} (increased from {} due to target WIS {})",
                            dmg, base_damage, target_wis
                        ),
                    )
                }
            };

            target.state_mut().apply_direct_damage(damage);
            enc_ctx.log(format!("Cast damages {}: {}", target.class(), msg));
        } else {
            let base_heal = 10;

            let (heal, msg) = match target_wis {
                0 => (base_heal, format!("{}", base_heal)),
                1.. => {
                    let h = base_heal * (target_wis + 1);
                    (
                        base_heal,
                        format!(
                            "{} (increased from {} due to target WIS {})",
                            h, base_heal, target_wis
                        ),
                    )
                }
                ..0 => {
                    let h = base_heal / (-target_wis + 1);
                    (
                        base_heal,
                        format!(
                            "{} (reduced from {} due to target WIS {})",
                            h, base_heal, target_wis
                        ),
                    )
                }
            };

            target.state_mut().heal(heal as u32);
            enc_ctx.log(format!("Cast heals {}: {}", target.class(), msg));
        }
    }
}

fn find_targets<'a>(
    cursor: &PlayerCursor,
    heroes: &'a mut Heroes,
    enemies: &'a mut Enemies,
    app_ctx: &mut AppContext,
    result_effect: &HeroSkillActionResultEffect,
) -> Vec<&'a mut Character> {
    let mut targets = vec![];

    match result_effect.impact {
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
        SkillEffectImpact::Random(target, radius) => {
            let characters = get_characters(target, heroes, enemies);
            let mut found = find_all(cursor.position(), radius.distance(), characters);
            if !found.is_empty() {
                let idx = app_ctx.random().next() as usize % found.len();
                let item = found.remove(idx);
                targets.push(item);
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
        SkillEffectImpactTarget::Enemy => {
            enemies.enemies_mut().map(|e| e.character_mut()).collect()
        }
        SkillEffectImpactTarget::Hero => heroes
            .heroes_mut()
            .iter_mut()
            .map(|e| e.character_mut())
            .collect(),
        SkillEffectImpactTarget::Any => {
            let enemies = enemies.enemies_mut().map(|e| e.character_mut());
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
    NoEnoughMana,
    DeadHero(HeroID),
    WrongTarget(SpellTarget),
    TargetIsOutOfRange(SkillDistance),
    SkillOnCd(f32),
}

#[derive(Clone)]
struct CastErrorImpl(CastError, Cooldown);

impl CastErrorImpl {
    pub fn new(error: CastError) -> Self {
        Self(error, Cooldown::waiting(3.0))
    }
}
