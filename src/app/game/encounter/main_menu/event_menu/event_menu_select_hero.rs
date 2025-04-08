use crate::app::app_context::AppContext;
use crate::app::event::action::attribute_check::AttributeCheck;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::event_menu::event_menu_page::EventMenuPage;
use crate::app::game::encounter::main_menu::event_menu::event_menu_state::EventMenuState;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

pub(super) struct EventMenuSelectHero {
    event: Event,
    action: Action,
    check: AttributeCheck,
    pub page: EventMenuPage,
}

impl EventMenuSelectHero {
    pub fn new(
        event: Event,
        player_squad: &Heroes,
        action: &Action,
        check: &AttributeCheck,
    ) -> Self {
        let requirements = check.requirements();

        let mut text = action.caption().to_string();
        text.push_str(format!("\nCheck: {}", requirements).as_str());
        let mut buttons: Vec<String> = player_squad
            .heroes()
            .iter()
            .map(|h| {
                let stats = h.character().stats().borrow().snapshot();

                let mut hero_stats = String::new();
                if requirements.str.is_some() {
                    hero_stats.push_str(format!(" STR:{}", stats.str).as_str());
                }
                if requirements.agl.is_some() {
                    hero_stats.push_str(format!(" AGL:{}", stats.agl).as_str())
                }
                if requirements.int.is_some() {
                    hero_stats.push_str(format!(" INT:{}", stats.int).as_str())
                }
                if requirements.sta.is_some() {
                    hero_stats.push_str(format!(" STA:{}", stats.sta).as_str())
                }
                if requirements.lck.is_some() {
                    hero_stats.push_str(format!(" LCK:{}", stats.lck).as_str())
                }

                format!("{} {}", h.id().name(), hero_stats)
            })
            .collect();

        buttons.push("Back".to_string());

        let page = EventMenuPage::new(text.as_str(), buttons);
        Self {
            event,
            action: action.clone(),
            check: check.clone(),
            page,
        }
    }

    pub fn handle_selected(
        &mut self,
        player_squad: &Heroes,
        selected: usize,
        app_ctx: &mut AppContext,
    ) -> Option<EventMenuState> {
        if selected == player_squad.heroes().len() {
            // check if player selected Back
            return Some(EventMenuState::select_action(&self.event));
        }

        let selected_hero = player_squad.heroes().get(selected);
        let selected_hero = if let Some(hero) = selected_hero {
            hero
        } else {
            println!(
                "Selected {} hero does not exist in {}",
                selected,
                player_squad.heroes().len()
            );
            return None;
        };

        let result = self
            .check
            .execute(selected_hero.character().stats_snapshot(), app_ctx.random());

        Some(EventMenuState::results(
            selected_hero.id(),
            result.label(),
            result.consequences().clone(),
        ))
    }
}
