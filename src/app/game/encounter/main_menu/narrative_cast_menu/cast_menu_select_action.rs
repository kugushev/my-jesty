use crate::app::app_context::AppContext;
use crate::app::common::ui::buttons_list::{ButtonsAction, ButtonsList};
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{UI_MARGIN_X, UI_MARGIN_Y, UI_PADDING_Y};
use crate::app::common::v_screen::SCREEN_HEIGHT_I32;
use crate::app::game::core::magic::narrative_spell::{NarrativeSpell, SpellActionResult};
use crate::app::game::encounter::main_menu::narrative_cast_menu::{
    CAST_MENU_DESCRIPTION_HEIGHT, CAST_MENU_WIDTH,
};
use crate::app::game::encounter::spells::spell_state_ref::SpellStateRef;
use crate::app::game::game_context::GameContext;
use crate::utils::SimpleRand;
use alloc::{format, vec};
use pd::graphics::api::Cache;
use pd::graphics::Graphics;

pub(super) struct CastMenuSelectAction {
    tb_description: TextBox,
    buttons_list: ButtonsList,
}

impl CastMenuSelectAction {
    pub(super) fn new(skill: &NarrativeSpell, random: &mut SimpleRand) -> Self {
        let text = format!("Cast: {}\n{}", skill.name, skill.description);
        let tb_description = TextBox::new(CAST_MENU_WIDTH, &text);

        let buttons_list = {
            // take random actions
            const ACTIONS_COUNT: usize = 3;
            let skill_actions_count = skill.actions.len();
            let mut indexes = vec![];
            while indexes.len() < ACTIONS_COUNT {
                let idx = random.next() as usize % skill_actions_count;
                if !indexes.contains(&idx) {
                    indexes.push(idx);
                }
            }

            let items = indexes
                .iter()
                .map(|i| skill.actions.get(*i).unwrap())
                .map(|a| {
                    let difficulty = &a.difficulty;
                    format!("{} Difficulty:{difficulty}", a.caption)
                })
                .collect();

            const BUTTONS_X: i32 = UI_MARGIN_X;
            const BUTTONS_Y: i32 = UI_MARGIN_Y + CAST_MENU_DESCRIPTION_HEIGHT + UI_PADDING_Y * 2;
            ButtonsList::new(
                items,
                BUTTONS_X,
                BUTTONS_Y,
                CAST_MENU_WIDTH,
                SCREEN_HEIGHT_I32 - BUTTONS_Y - UI_MARGIN_Y,
            )
        };

        Self {
            tb_description,
            buttons_list,
        }
    }

    pub(super) fn update(
        &mut self,
        spell_ref: &SpellStateRef,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) -> Option<SpellActionResult> {
        self.tb_description.update(app_ctx);
        let buttons_action = self.buttons_list.update(app_ctx);
        if matches!(buttons_action, ButtonsAction::Clicked) {
            let index = self.buttons_list.index();

            let borrowed = spell_ref
                .borrow_mut();
            let spell = borrowed
                .spell()
                .as_narrative_spell()
                .expect("It has to be narrative spell");

            if let Some(selected_action) = spell.actions.get(index) {
                let result = selected_action.execute(app_ctx.random(), game_ctx.magic());

                Some(result.clone())
            } else {
                println!("Invalid selected action");
                None
            }
        } else {
            None
        }
    }

    pub(crate) fn draw(&mut self, gfx: &mut Graphics<Cache>) {
        self.tb_description.draw_and_clean_topdown(
            UI_MARGIN_X,
            UI_MARGIN_Y,
            CAST_MENU_DESCRIPTION_HEIGHT,
            gfx,
        );

        self.buttons_list.draw(gfx);
    }
}
