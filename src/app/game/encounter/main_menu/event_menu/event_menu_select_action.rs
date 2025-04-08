use crate::app::app_context::AppContext;
use crate::app::event::action::executor::Executor;
use crate::app::event::Event;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::event_menu::event_menu_page::EventMenuPage;
use crate::app::game::encounter::main_menu::event_menu::event_menu_state::EventMenuState;
use alloc::format;
use alloc::string::ToString;

pub(super) struct EventMenuSelectAction {
    event: Event,
    pub page: EventMenuPage,
}

impl EventMenuSelectAction {
    pub(super) fn new(event: &Event) -> Self {
        let buttons = event
            .actions
            .iter()
            .map(|a| match a.executor() {
                Executor::Simple { .. } => a.caption().to_string(),
                Executor::AttributeCheck(check) => {
                    format!("{} {}", a.caption(), check.requirements())
                }
            })
            .collect();
        let page = EventMenuPage::new(&event.description, buttons);
        Self {
            event: event.clone(),
            page,
        }
    }

    pub(super) fn handle_selected(
        &mut self,
        selected: usize,
        player_squad: &Heroes,
        app_ctx: &mut AppContext,
    ) -> Option<EventMenuState> {
        let selected_action = self.event.actions.get(selected);
        let selected_action = if let Some(action) = selected_action {
            action
        } else {
            println!(
                "Selected {} action does not exist in {}",
                selected,
                self.event.actions.len()
            );
            return None;
        };

        let new_state = match selected_action.executor() {
            Executor::Simple { label, consequences} => {
                let rand_hero = app_ctx
                    .random()
                    .next_range(0, player_squad.heroes().len() as i32);
                let rand_hero = &player_squad.heroes()[rand_hero as usize];

                EventMenuState::results(rand_hero.id(), label, consequences.clone())
            }
            Executor::AttributeCheck(check) => EventMenuState::select_hero(
                self.event.clone(),
                player_squad,
                selected_action,
                check,
            ),
        };

        Some(new_state)
    }
}
