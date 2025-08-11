use crate::app::app_context::AppContext;
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence;
use crate::app::game::core::attack::attacker::Attackable;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::event_menu::event_menu_page::EventMenuPage;
use crate::app::game::encounter::map::zone::Zone;
use alloc::string::ToString;
use alloc::vec::Vec;
use alloc::{format, vec};

pub(super) struct EventMenuResults {
    hero_id: HeroID,
    consequences: Vec<Consequence>,
    pub page: EventMenuPage,
}

impl EventMenuResults {
    pub(super) fn new(hero_id: HeroID, action_result: ActionResult) -> Self {
        let (label, consequences) = action_result.destruct();
        let mut text = label.to_string();
        if !consequences.is_empty() {
            text.push_str(format!("\nConsequences to {}:", hero_id.name()).as_str());
            for consequence in &consequences {
                text.push_str(format!("\n {}", consequence).as_str());
            }
        } else {
            text.push_str("\n No consequences");
        }

        let page = EventMenuPage::new(&text, vec!["Ok".to_string()]);
        Self {
            hero_id,
            consequences,
            page,
        }
    }

    pub(super) fn apply_results(
        &self,
        player_squad: &mut Heroes,
        event_zone: Zone,
        enemies: &mut Enemies,
        app_ctx: &mut AppContext,
        enc_ctx: &mut EncounterContext,
    ) {
        self.apply_to_single_hero(player_squad, app_ctx, enc_ctx);
        self.apply_to_all_heroes(player_squad, app_ctx, enc_ctx);
        self.apply_to_enemies(enemies, event_zone, app_ctx, enc_ctx);
    }

    fn apply_to_single_hero(
        &self,
        player_squad: &mut Heroes,
        app_ctx: &mut AppContext,
        enc_ctx: &mut EncounterContext,
    ) {
        let hero = player_squad.find_mut(self.hero_id);
        let hero = match hero {
            None => {
                println!("No such hero found {}, take random", self.hero_id.name());
                let rand_hero = app_ctx
                    .random()
                    .next_range(0, player_squad.heroes().len() as i32);
                &mut player_squad.heroes_mut()[rand_hero as usize]
            }
            Some(hero) => hero,
        };

        for consequence in &self.consequences {
            consequence.apply_to_hero(hero, app_ctx, enc_ctx);
        }
    }

    fn apply_to_all_heroes(
        &self,
        player_squad: &mut Heroes,
        app_ctx: &mut AppContext,
        enc_ctx: &mut EncounterContext,
    ) {
        let heroes = player_squad.heroes_mut();
        for consequence in &self.consequences {
            consequence.apply_to_all(heroes, app_ctx, enc_ctx);
        }
    }

    fn apply_to_enemies(
        &self,
        enemies: &mut Enemies,
        event_zone: Zone,
        app_ctx: &mut AppContext,
        enc_ctx: &mut EncounterContext,
    ) {
        let mut target = None;
        for enemy in enemies.enemies_mut() {
            if event_zone.is_in_zone(enemy.position()) {
                if app_ctx.random().toss_coin() {
                    target = Some(enemy);
                    break;
                }
            }
        }

        if let Some(target) = target {
            for consequence in &self.consequences {
                consequence.apply_to_enemy(target.character_mut())
            }
        }

        // todo: handle AOE results
    }
}
