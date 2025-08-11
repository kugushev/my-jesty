mod event_menu_page;
mod event_menu_results;
mod event_menu_select_action;
mod event_menu_select_hero;
mod event_menu_state;

use crate::app::app_context::AppContext;
use crate::app::common::ui::{UI_LINE_HEIGHT, UI_MARGIN_X, UI_MARGIN_Y};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::event::Event;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::events_view::EventsView;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::event_menu::event_menu_state::EventMenuState;
use crate::app::game::encounter::map::zone::Zone;
use crate::app::game::game_context::GameContext;
use alloc::rc::Rc;
use core::cell::RefCell;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt};
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::event_qte::EventsQte;

pub(super) struct EventMenu {
    event: Rc<Event>,
    event_zone: Zone,
    frame: Rc<Bitmap<bitmap::api::Cache>>,
    state: Rc<RefCell<EventMenuState>>,
}

const EVENT_MENU_DESCRIPTION_HEIGHT: i32 = SCREEN_HEIGHT_I32 - UI_MARGIN_Y * 2 - UI_LINE_HEIGHT * 5;
const EVENT_MENU_WIDTH: i32 = SCREEN_WIDTH_I32 - UI_MARGIN_X * 2;

impl EventMenu {
    pub(super) fn new(event: Event, zone: Zone) -> Self {
        let background =
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperHorizontal1")
                .expect("papyrusPaper");

        let state = EventMenuState::select_action(&event);

        Self {
            event: Rc::new(event),
            event_zone: zone,
            frame: Rc::new(background),
            state: Rc::new(RefCell::new(state)),
        }
    }

    pub(super) fn update(
        &mut self,
        heroes: &mut Heroes,
        enemies: &mut Enemies,
        events: &mut EventsView,
        qte: &mut EventsQte,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
        mission_ctx: &mut EncounterContext,
    ) {
        {
            // update
            let mut state = self.state.borrow_mut();
            let next_state = state.update(
                &self.event,
                heroes,
                enemies,
                events,
                qte,
                self.event_zone,
                app_ctx,
                mission_ctx
            );
            if let Some(next_state) = next_state {
                *state = next_state;
            }
        }

        {
            // draw
            let state = self.state.clone();

            let frame = self.frame.clone();
            app_ctx.gfx().defer(move |gfx| {
                gfx.clear(Color::WHITE.into());

                state.borrow_mut().draw(gfx);
                gfx.draw(frame.as_ref(), 0, 0, BitmapFlip::Unflipped);
            });
        }
    }
}
