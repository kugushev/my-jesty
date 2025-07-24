mod cast_menu_results;
mod cast_menu_select_action;
mod cast_menu_state;

use crate::app::app_context::AppContext;
use crate::app::common::ui::{draw_navigation_tips, UI_LINE_HEIGHT, UI_MARGIN_X, UI_MARGIN_Y};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::skills::hero_skill::HeroSkill;
use crate::app::game::encounter::casts::Casts;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::cast_menu::cast_menu_state::CastMenuState;
use crate::app::game::game_context::GameContext;
use crate::utils::{SimpleRand, ThatIsFine};
use alloc::rc::Rc;
use core::cell::RefCell;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt};

pub(super) struct CastMenu {
    skill: Rc<HeroSkill>,
    hero_id: HeroID,
    frame: Rc<Bitmap<bitmap::api::Cache>>,
    state: Rc<RefCell<CastMenuState>>,
}

const CAST_MENU_DESCRIPTION_HEIGHT: i32 = SCREEN_HEIGHT_I32 - UI_MARGIN_Y * 2 - UI_LINE_HEIGHT * 5;
const CAST_MENU_WIDTH: i32 = SCREEN_WIDTH_I32 - UI_MARGIN_X * 2;

impl CastMenu {
    pub(super) fn new(skill: HeroSkill, hero_id: HeroID, heroes: &Heroes, random: &mut SimpleRand) -> Self {
        let background =
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperHorizontal1")
                .expect("papyrusPaper");

        let state = if let Some(hero) = heroes.find(hero_id) {
            CastMenuState::select_action(&skill, hero, random)
        } else {
            println!("Unable to find hero. Fallback first partial_success action");
            CastMenuState::results(None)
        };

        Self {
            skill: Rc::new(skill),
            hero_id,
            frame: Rc::new(background),
            state: Rc::new(RefCell::new(state)),
        }
    }

    pub(super) fn update(
        &mut self,
        casts: &mut Casts,
        player_squad: &mut Heroes,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
        mission_ctx: &mut EncounterContext,
    ) {
        {
            // update
            let mut state = self.state.borrow_mut();
            let next_state = state.update(
                &self.skill,
                self.hero_id,
                casts,
                player_squad,
                app_ctx,
                mission_ctx,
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
