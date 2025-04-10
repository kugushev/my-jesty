use crate::app::app_context::AppContext;
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::encounter::deck::Deck;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::event_menu::event_menu_page::EventMenuPage;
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
            text.push_str(format!("\n Consequences to {}:", hero_id.name()).as_str());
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
        deck: &mut Deck,
        app_ctx: &mut AppContext,
    ) {
        self.apply_to_hero(player_squad, app_ctx, deck);
        self.apply_to_all(player_squad, app_ctx, deck);
    }

    fn apply_to_hero(&self, player_squad: &mut Heroes, app_ctx: &mut AppContext, deck: &mut Deck) {
        let hero = player_squad
            .heroes_mut()
            .iter_mut()
            .find(|h| h.id() == self.hero_id);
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
            consequence.apply_to_hero(hero.character_mut(), deck, self.hero_id, app_ctx);
        }
    }

    fn apply_to_all(&self, player_squad: &mut Heroes, app_ctx: &mut AppContext, deck: &mut Deck) {
        let mut heroes = player_squad
            .heroes_mut()
            .iter_mut()
            .map(|h| (h.id(), h.character_mut()))
            .collect();
        for consequence in &self.consequences {
            consequence.apply_to_all(&mut heroes, deck, app_ctx);
        }
    }
}
