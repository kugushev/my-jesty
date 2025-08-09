use crate::app::app_context::AppContext;
use crate::app::common::ui::buttons_list::{ButtonsAction, ButtonsList};
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{draw_navigation_tips, LineGen, UI_MARGIN_X, UI_MARGIN_Y};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::core::magic::spell::Spell;
use crate::app::game::encounter::constants::UI_MAGIC_FOOTER_HEIGHT;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::spells::spell_state_ref::SpellStateRef;
use crate::app::game::encounter::spells::spells_state::SpellsState;
use crate::app::game::encounter::spells::{CastsHand, Spells};
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::cell::RefCell;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapDrawMode, BitmapDrawModeExt, BitmapFlip, BitmapFlipExt};

pub(super) struct MagicMenu {
    background: Rc<Bitmap<bitmap::api::Cache>>,
    selector: Rc<RefCell<ButtonsList>>,
    description: Rc<RefCell<TextBox>>,
}

const PAGE_WIDTH: i32 = SCREEN_WIDTH_I32 / 2 - 2 * UI_MARGIN_X;

impl MagicMenu {
    pub(super) fn new(game_ctx: &mut GameContext, enc_ctx: &EncounterContext) -> MagicMenu {
        let background = Rc::new(
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperHalf")
                .expect("papyrusPaperHalf"),
        );

        let buttons = game_ctx
            .magic()
            .book()
            .iter()
            .map(|skill| skill.name().to_string())
            .collect();
        let selector = ButtonsList::new(
            buttons,
            UI_MARGIN_X,
            UI_MARGIN_Y,
            PAGE_WIDTH,
            SCREEN_HEIGHT_I32 - 2 * UI_MARGIN_Y - UI_MAGIC_FOOTER_HEIGHT,
        );

        let description = get_description_view(&selector, enc_ctx.spells().spells())
            .unwrap_or_else(|| TextBox::new(PAGE_WIDTH, "..."));

        Self {
            background,
            selector: Rc::new(RefCell::new(selector)),
            description: Rc::new(RefCell::new(description)),
        }
    }

    pub(super) fn update(
        &mut self,
        casts: &mut Spells,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext,
    ) {
        let selected = self.update_selector(app_ctx, enc_ctx.spells());
        let selected = if let Some(selected) = selected {
            selected
        } else {
            println!("Error: selected skill not found!");
            return;
        };

        self.update_assign(selected.clone(), casts, app_ctx);

        self.description.borrow_mut().update(app_ctx);

        let background = self.background.clone();
        let selector = self.selector.clone();
        let description = self.description.clone();
        let selected_name = selected.borrow_mut().spell().name();
        let player_power = game_ctx.magic().power().get();

        app_ctx.gfx().defer(move |gfx| {
            gfx.clear(Color::WHITE.into());

            let mut selector_ref = selector.borrow_mut();
            selector_ref.draw(gfx);

            // draw details
            const SEPARATOR: i32 = 200;
            const LEFT_X: i32 = SEPARATOR + UI_MARGIN_X;

            const BORDER_HEIGHT_BOTTOM: i32 = 10;

            let mut line_gen = LineGen::new(UI_MARGIN_Y);
            let player_power_y = line_gen.next();
            let separator_y = line_gen.next();
            let name_y = line_gen.next();
            line_gen.next();
            let description_y = line_gen.next();

            description.borrow_mut().draw_and_clean_topdown(
                LEFT_X,
                description_y,
                SCREEN_HEIGHT_I32 - description_y - BORDER_HEIGHT_BOTTOM,
                gfx,
            );

            gfx.draw_text(
                format!("Magic Power: {player_power}"),
                LEFT_X,
                player_power_y,
            )
            .fine();
            gfx.draw_line(
                LEFT_X,
                separator_y,
                SCREEN_WIDTH_I32 - UI_MARGIN_X,
                separator_y,
                1,
                Color::BLACK.into(),
            );

            gfx.draw_text(format!("> {selected_name}"), LEFT_X, name_y)
                .fine();

            // draw background
            let previous = gfx.set_draw_mode(BitmapDrawMode::WhiteTransparent);
            gfx.draw(background.as_ref(), 0, 0, BitmapFlip::Unflipped);
            gfx.draw(background.as_ref(), SEPARATOR, 0, BitmapFlip::Unflipped);
            let _ = gfx.set_draw_mode(previous);
        });

        casts.defer_draw_footer_ui(SCREEN_HEIGHT_I32 - UI_MAGIC_FOOTER_HEIGHT, true, app_ctx);

        app_ctx.gfx().defer(move |gfx| {
            draw_navigation_tips(gfx, true).fine();
        });
    }

    fn update_selector<'a>(
        &mut self,
        app_ctx: &mut AppContext,
        spells: &'a SpellsState,
    ) -> Option<&'a SpellStateRef> {
        let buttons_action = self.selector.borrow_mut().update(app_ctx);
        match buttons_action {
            ButtonsAction::None => {}
            ButtonsAction::Changed => {
                if let Some(new_description) =
                    get_description_view(&self.selector.borrow(), spells.spells())
                {
                    self.description.replace(new_description);
                }
            }
            ButtonsAction::Clicked => {}
        }

        spells.spells().get(self.selector.borrow().index())
    }

    fn update_assign(&self, selected: SpellStateRef, casts: &mut Spells, app_ctx: &mut AppContext) {
        let buttons_tracker = app_ctx.buttons_tracker();
        let assign_hand = if buttons_tracker.left().pressed_this_frame() {
            CastsHand::B
        } else if buttons_tracker.right().pressed_this_frame() {
            CastsHand::A
        } else {
            return;
        };

        casts.change_skill(selected, assign_hand);
    }
}

fn get_description_view(selector: &ButtonsList, spells: &Vec<SpellStateRef>) -> Option<TextBox> {
    let selected = spells.get(selector.index())?;
    Some(TextBox::new(
        PAGE_WIDTH,
        selected.borrow_mut().spell().description(),
    ))
}
