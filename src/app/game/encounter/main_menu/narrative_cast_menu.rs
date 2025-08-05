mod cast_menu_results;
mod cast_menu_select_action;
mod cast_menu_state;

use crate::app::app_context::AppContext;
use crate::app::common::ui::{draw_navigation_tips, UI_LINE_HEIGHT, UI_MARGIN_X, UI_MARGIN_Y};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::main_menu::narrative_cast_menu::cast_menu_state::CastMenuState;
use crate::app::game::encounter::spells::spell_state_ref::SpellStateRef;
use crate::app::game::encounter::spells::{CastsHand, Spells};
use crate::app::game::game_context::GameContext;
use crate::utils::{SimpleRand, ThatIsFine};
use alloc::rc::Rc;
use core::cell::RefCell;
use core::ops::{Deref, DerefMut};
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt};

pub(super) struct CastMenu {
    spell_ref: SpellStateRef,
    hand: CastsHand,
    frame: Rc<Bitmap<bitmap::api::Cache>>,
    state: Rc<RefCell<CastMenuState>>,
}

const CAST_MENU_DESCRIPTION_HEIGHT: i32 = SCREEN_HEIGHT_I32 - UI_MARGIN_Y * 2 - UI_LINE_HEIGHT * 5;
const CAST_MENU_WIDTH: i32 = SCREEN_WIDTH_I32 - UI_MARGIN_X * 2;

impl CastMenu {
    pub(super) fn new(spell_ref: SpellStateRef, hand: CastsHand, random: &mut SimpleRand) -> Self {
        let background =
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperHorizontal1")
                .expect("papyrusPaper");

        let state = {
            let borrowed = spell_ref.borrow_mut();
            let spell = borrowed
                .spell()
                .as_narrative_spell()
                .expect("It has to be a narrative spell");

            CastMenuState::select_action(spell, random)
        };

        Self {
            spell_ref,
            hand,
            frame: Rc::new(background),
            state: Rc::new(RefCell::new(state)),
        }
    }

    pub(super) fn update(
        &mut self,
        casts: &mut Spells,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext,
    ) {
        {
            // update
            let mut state = self.state.borrow_mut();
            let next_state = state.update(
                &self.spell_ref,
                self.hand,
                casts,
                app_ctx,
                game_ctx,
                enc_ctx,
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

                draw_navigation_tips(gfx, true).fine();
            });
        }
    }
}
