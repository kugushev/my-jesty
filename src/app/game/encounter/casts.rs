use crate::app::app_context::AppContext;
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::core::attack::attacker::Attackable;
use crate::app::game::core::character::character_stats::CharacterStatsSnapshot;
use crate::app::game::core::character::Character;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::skills::conjuration::Conjuration;
use crate::app::game::core::skills::hero_skill::{
    HeroSkillActionResult, HeroSkillActionResultEffect,
};
use crate::app::game::core::skills::skill_effect::SkillEffect;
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

pub mod skill_to_cast;

pub struct Casts {
    current_skill: Rc<RefCell<SkillToCast>>,
    mana: f32,
    footer_bitmap: Rc<Bitmap<bitmap::api::Cache>>,
    deferred_skill: Option<DeferredSkill>,
}

struct DeferredSkill(HeroSkillActionResult, HeroID);

impl Default for Casts {
    fn default() -> Self {
        let footer =
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperClipped")
                .expect("papyrusPaperClipped");

        Self {
            current_skill: Rc::new(RefCell::new(SkillToCast::Conjuration(
                Conjuration::hp_potion(),
            ))),
            mana: 0.0,
            footer_bitmap: Rc::new(footer),
            deferred_skill: None,
        }
    }
}

const CAST_COST: f32 = 1.0;

impl Casts {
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
        self.handle_b(player_cursor, heroes, map, app_ctx, enc_ctx);
        self.draw_ui(app_ctx);
    }

    fn handle_deferred(
        &mut self,
        cursor: &PlayerCursor,
        heroes: &mut Heroes,
        enemies: &mut Enemies,
        map: &mut Map,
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

        let sender_stats = if let Some(sender) = heroes.find(sender_id) {
            sender.character().stats_snapshot()
        } else {
            println!("Unable for find sender {sender_id:?}");
            return;
        };

        for result_effect in skill_result.effects {
            let targets = find_targets(cursor, heroes, enemies, app_ctx, sender_id, &result_effect);
            println!("Found targets {}", targets.len());
            apply_effect(&result_effect.effect, targets, sender_stats, enc_ctx);
        }
    }

    fn handle_income(&mut self, app_ctx: &mut AppContext) {
        const INCOME: f32 = 0.1;
        self.mana += app_ctx.delta_time() * INCOME;
    }

    fn handle_b(
        &mut self,
        player_cursor: &PlayerCursor,
        heroes: &Heroes,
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
                    // todo: check distance before casting: is casting viable?
                    // and show tip: the same if hero dead - temporary instead of skill text

                    if let Some(hero) = heroes.find(*hero_id) {
                        if hero.character().state().is_dying() {
                            enc_ctx.log("Unable to cast: Hero is dead!".to_string());
                            return;
                        }
                    } else {
                        println!("Error: Unable to find hero with id {:?}", hero_id);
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

            let mana_ui = format!("Ⓑ: Cast '{}' [{}]", current_skill.borrow().name(), casts);
            gfx.draw_text(mana_ui, 64, Y + 20).fine();
        });
    }
}

fn apply_effect(
    effect: &SkillEffect,
    targets: Vec<&mut Character>,
    sender_stats: CharacterStatsSnapshot,
    enc_ctx: &mut EncounterContext,
) {
    for target in targets {
        match effect {
            SkillEffect::SmallDamage => {
                let damage = sender_stats.level.value() * 5;
                target.state_mut().apply_direct_damage(damage as i32);
                enc_ctx.log(format!("Cast damages {}: {}", target.class(), damage));
            }
            SkillEffect::MediumDamage => {
                let damage = sender_stats.level.value() * 20;
                target.state_mut().apply_direct_damage(damage as i32);
                enc_ctx.log(format!("Cast damages {}: {}", target.class(), damage));
            }
        }
    }
}

fn find_targets<'a>(
    cursor: &PlayerCursor,
    heroes: &'a mut Heroes,
    enemies: &'a mut Enemies,
    app_ctx: &mut AppContext,
    sender_id: HeroID,
    result_effect: &HeroSkillActionResultEffect,
) -> Vec<&'a mut Character> {
    let mut targets = vec![];

    match result_effect.target {
        SkillTarget::SenderHimself => {
            if let Some(sender) = heroes.find_mut(sender_id) {
                targets.push(sender.character_mut());
            }
        }
        SkillTarget::UnderCursorFirstEnemy => {
            let mut first = None;
            let mut lowest_distance = f32::MAX;
            for enemy in enemies.enemies_mut() {
                let distance = enemy
                    .character()
                    .position()
                    .best_distance(cursor.position());
                if distance < lowest_distance {
                    lowest_distance = distance;
                    first = Some(enemy)
                }
            }

            if let Some(first) = first {
                targets.push(first.character());
            }
        }
        SkillTarget::UnderCursorAllEnemies => {
            let expected_distance = result_effect.radius.distance();

            for enemy in enemies.enemies_mut() {
                let distance = enemy
                    .character()
                    .position()
                    .best_distance(cursor.position());
                if distance <= expected_distance {
                    targets.push(enemy.character());
                }
            }
        }
        SkillTarget::AroundHeroFirstEnemy => {
            if let Some(sender) = heroes.find_mut(sender_id) {
                let sender_position = sender.position();
                let expected_distance = result_effect.radius.distance();

                let mut first = None;
                let mut lowest_distance = f32::MAX;
                for enemy in enemies.enemies_mut() {
                    let distance = enemy.character().position().best_distance(sender_position);

                    if distance > expected_distance {
                        continue;
                    }

                    if distance < lowest_distance {
                        lowest_distance = distance;
                        first = Some(enemy)
                    }
                }

                if let Some(first) = first {
                    targets.push(first.character());
                }
            }
        }
        SkillTarget::AroundHeroRandomAlly => {
            if let Some(sender) = heroes.find_mut(sender_id) {
                let sender_position = sender.position();
                let expected_distance = result_effect.radius.distance();

                for hero in heroes.heroes_mut() {
                    if hero.id() == sender_id {
                        continue;
                    }

                    if hero.position().best_distance(sender_position) > expected_distance {
                        continue;
                    }

                    if app_ctx.random().toss_coin() {
                        targets.push(hero.character_mut());
                        break;
                    }
                }
            }
        }
        SkillTarget::AroundHeroAllEnemies => {
            if let Some(sender) = heroes.find_mut(sender_id) {
                let sender_position = sender.position();
                let expected_distance = result_effect.radius.distance();

                for enemy in enemies.enemies_mut() {
                    let distance = enemy.character().position().best_distance(sender_position);
                    if distance <= expected_distance {
                        targets.push(enemy.character());
                    }
                }
            }
        }
        SkillTarget::AroundHeroAllAllies => {
            if let Some(sender) = heroes.find_mut(sender_id) {
                let sender_position = sender.position();
                let expected_distance = result_effect.radius.distance();

                for hero in heroes.heroes_mut() {
                    if hero.id() == sender_id {
                        continue;
                    }

                    if hero.position().best_distance(sender_position) > expected_distance {
                        continue;
                    }

                    targets.push(hero.character_mut());
                }
            }
        }
    }

    targets
}
