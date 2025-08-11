use crate::app::app_context::AppContext;
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::event_qte::EventsQte;
use crate::app::game::encounter::events_view::EventsView;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::event_menu::event_menu_page::EventMenuPage;
use crate::app::game::encounter::main_menu::event_menu::event_menu_results::EventMenuResults;
use crate::app::game::encounter::main_menu::event_menu::event_menu_select_action::EventMenuSelectAction;
use crate::app::game::encounter::main_menu::event_menu::event_menu_select_hero::EventMenuSelectHero;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::encounter::map::zone::Zone;
use crate::app::hardcode::temp_qte::LUCKY_STRIKE;
use pd::graphics::api::Cache;
use pd::graphics::Graphics;

pub(super) enum EventMenuState {
    SelectAction(EventMenuSelectAction),
    SelectHero(EventMenuSelectHero),
    Results(EventMenuResults),
}

impl EventMenuState {
    pub(super) fn select_action(event: &Event) -> EventMenuState {
        EventMenuState::SelectAction(EventMenuSelectAction::new(event))
    }

    pub(super) fn select_hero(player_squad: &Heroes, action: &Action) -> EventMenuState {
        EventMenuState::SelectHero(EventMenuSelectHero::new(player_squad, action))
    }

    pub(super) fn results(hero_id: HeroID, action_result: ActionResult) -> EventMenuState {
        EventMenuState::Results(EventMenuResults::new(hero_id, action_result))
    }

    pub(super) fn update(
        &mut self,
        event: &Event,
        heroes: &mut Heroes,
        enemies: &mut Enemies,
        events: &mut EventsView,
        qte: &mut EventsQte,
        event_zone: Zone,
        app_ctx: &mut AppContext,
        enc_ctx: &mut EncounterContext,
    ) -> Option<EventMenuState> {
        let page = self.unwrap_page_mut();
        let selected = page.update(app_ctx);

        let selected = match selected {
            Some(selected) => selected,
            None => return None,
        };

        match self {
            EventMenuState::SelectAction(obj) => {
                obj.handle_selected(event, selected, heroes, app_ctx)
            }
            EventMenuState::SelectHero(obj) => {
                obj.handle_selected(event, event_zone, heroes, selected, app_ctx)
            }
            EventMenuState::Results(obj) => {
                obj.apply_results(heroes, event_zone, enemies, app_ctx, enc_ctx);

                // todo: fix this hack
                if event.caption == LUCKY_STRIKE {
                    qte.complete_event(event_zone);
                } else {
                    events.complete_event(event_zone);
                }

                enc_ctx.open_menu(MainMenuIntent::BackToGame);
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
