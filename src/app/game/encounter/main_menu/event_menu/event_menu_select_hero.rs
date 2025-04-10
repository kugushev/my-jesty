use crate::app::app_context::AppContext;
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::event_menu::event_menu_page::EventMenuPage;
use crate::app::game::encounter::main_menu::event_menu::event_menu_state::EventMenuState;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

pub(super) struct EventMenuSelectHero {
    action: Action,
    pub page: EventMenuPage,
}

impl EventMenuSelectHero {
    pub fn new(player_squad: &Heroes, action: &Action) -> Self {
        let mut text = action.caption();
        let mut buttons: Vec<String> = player_squad
            .heroes()
            .iter()
            .map(|h| {
                let stats = h.character().stats().borrow().snapshot();

                let mut hero_stats = String::new();
                for attribute in action.attribute_check() {
                    let value = attribute.get_value(stats);
                    hero_stats.push_str(format!(" {}:{}", attribute, value).as_str());
                }

                format!("{} {}", h.id().name(), hero_stats)
            })
            .collect();

        buttons.push("Back".to_string());

        let page = EventMenuPage::new(text.as_str(), buttons);
        Self {
            action: action.clone(),
            page,
        }
    }

    pub fn handle_selected(
        &mut self,
        event: &Event,
        player_squad: &Heroes,
        selected: usize,
        app_ctx: &mut AppContext,
    ) -> Option<EventMenuState> {
        if selected == player_squad.heroes().len() {
            // check if player selected Back
            return Some(EventMenuState::select_action(event));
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

        // let result = self
        //     .action
        //     .execute(selected_hero.character().stats_snapshot(), app_ctx.random());

        None
        // match result {
        //     ActionResult::None => None,
        //     ActionResult::Result {
        //         label,
        //         consequences,
        //     } => Some(EventMenuState::results(
        //         selected_hero.id(),
        //         label,
        //         consequences.to_vec(),
        //     )),
        // }
    }
}
