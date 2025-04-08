use crate::app::app_context::AppContext;
use crate::app::event::action::attribute_check::AttributeCheck;
use crate::app::event::action::consequence::Consequence;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::encounter::deck::Deck;
use crate::app::game::encounter::events::MissionEvents;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::event_menu::event_menu_page::EventMenuPage;
use crate::app::game::encounter::main_menu::event_menu::event_menu_results::EventMenuResults;
use crate::app::game::encounter::main_menu::event_menu::event_menu_select_action::EventMenuSelectAction;
use crate::app::game::encounter::main_menu::event_menu::event_menu_select_hero::EventMenuSelectHero;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::encounter::map::zone::Zone;
use crate::app::game::encounter::encounter_context::EncounterContext;
use alloc::vec::Vec;
use pd::graphics::api::Cache;
use pd::graphics::Graphics;

pub(super) enum EventMenuState {
    SelectAction(EventMenuSelectAction),
    SelectHero(EventMenuSelectHero),
    Results(EventMenuResults),
}

impl EventMenuState {
    pub(super) fn new(event: &Event) -> Self {
        Self::select_action(event)
    }

    pub(super) fn select_action(event: &Event) -> EventMenuState {
        EventMenuState::SelectAction(EventMenuSelectAction::new(event))
    }

    pub(super) fn select_hero(
        event: Event,
        player_squad: &Heroes,
        action: &Action,
        check: &AttributeCheck,
    ) -> EventMenuState {
        EventMenuState::SelectHero(EventMenuSelectHero::new(event, player_squad, action, check))
    }

    pub(super) fn results(
        hero_id: HeroID,
        title: &str,
        consequences: Vec<Consequence>,
    ) -> EventMenuState {
        EventMenuState::Results(EventMenuResults::new(hero_id, title, consequences))
    }

    pub(super) fn update(
        &mut self,
        player_squad: &mut Heroes,
        deck: &mut Deck,
        events: &mut MissionEvents,
        event_zone: Zone,
        app_ctx: &mut AppContext,
        mission_ctx: &mut EncounterContext,
    ) -> Option<EventMenuState> {
        let page = self.unwrap_page_mut();
        let selected = page.update(app_ctx);

        let selected = match selected {
            Some(selected) => selected,
            None => return None,
        };

        match self {
            EventMenuState::SelectAction(obj) => {
                obj.handle_selected(selected, player_squad, app_ctx)
            }
            EventMenuState::SelectHero(obj) => obj.handle_selected(player_squad, selected, app_ctx),
            EventMenuState::Results(obj) => {
                obj.apply_results(player_squad, deck, app_ctx);

                events.complete_event(event_zone);
                mission_ctx.open_menu(MainMenuIntent::BackToGame);
                None
            }
        }
    }

    pub(super) fn draw(&mut self, gfx: &mut Graphics<Cache>) {
        let page = self.unwrap_page_mut();
        page.draw(gfx);
    }

    fn unwrap_page_mut(&mut self) -> &mut EventMenuPage {
        match self {
            EventMenuState::SelectAction(obj) => &mut obj.page,
            EventMenuState::SelectHero(obj) => &mut obj.page,
            EventMenuState::Results(obj) => &mut obj.page,
        }
    }
}
