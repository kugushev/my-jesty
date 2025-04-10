use crate::app::app_context::AppContext;
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::Event;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::event_menu::event_menu_page::EventMenuPage;
use crate::app::game::encounter::main_menu::event_menu::event_menu_state::EventMenuState;
use alloc::vec;

pub(super) struct EventMenuSelectAction {
    pub page: EventMenuPage,
}

impl EventMenuSelectAction {
    pub(super) fn new(event: &Event) -> Self {
        let buttons = event.actions().iter().map(|a| a.caption()).collect();
        let page = EventMenuPage::new(&event.description(), buttons);
        Self { page }
    }

    pub(super) fn handle_selected(
        &mut self,
        event: &Event,
        selected: usize,
        player_squad: &Heroes,
        app_ctx: &mut AppContext,
    ) -> Option<EventMenuState> {
        // let selected_action = event.actions().get(selected);
        // let selected_action = if let Some(action) = selected_action {
        //     action
        // } else {
        //     println!(
        //         "Selected {} action does not exist in {}",
        //         selected,
        //         event.actions().len()
        //     );
            return None;
        // };

        // let new_state = if selected_action.attribute_check().is_empty() {
        //     let rand_hero = app_ctx
        //         .random()
        //         .next_range(0, player_squad.heroes().len() as i32);
        //     let rand_hero = &player_squad.heroes()[rand_hero as usize];
        //
        //     let result = selected_action.success();
        //     let (label, consequences) = match result {
        //         ActionResult::Result {
        //             label,
        //             consequences,
        //         } => (*label, consequences.clone()),
        //         ActionResult::None => {
        //             println!("Invalid success action, looks line bug");
        //             ("Ok", vec![])
        //         }
        //     };
        //
        //     EventMenuState::results(rand_hero.id(), label, consequences)
        // } else {
        //     EventMenuState::select_hero(player_squad, selected_action)
        // };
        //
        // Some(new_state)

        None
    }
}
