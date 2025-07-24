use crate::app::app_context::AppContext;
use crate::app::common::ui::buttons_list::{ButtonsAction, ButtonsList};
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{UI_MARGIN_X, UI_MARGIN_Y, UI_PADDING_Y};
use crate::app::common::v_screen::SCREEN_HEIGHT_I32;
use crate::app::game::core::skills::hero_skill::{HeroSkill, HeroSkillActionResult};
use crate::app::game::encounter::heroes::hero::Hero;
use crate::app::game::encounter::main_menu::cast_menu::{
    CAST_MENU_DESCRIPTION_HEIGHT, CAST_MENU_WIDTH,
};
use crate::utils::SimpleRand;
use alloc::{format, vec};
use pd::graphics::api::Cache;
use pd::graphics::Graphics;

pub(super) struct CastMenuSelectAction {
    tb_description: TextBox,
    buttons_list: ButtonsList,
}

impl CastMenuSelectAction {
    pub(super) fn new(skill: &HeroSkill, hero: &Hero, random: &mut SimpleRand) -> Self {
        let text = format!(
            "Cast: {}\nComplexity: {}\n{}",
            skill.name,
            HeroSkill::skill_complexity(hero),
            skill.description
        );
        let tb_description = TextBox::new(CAST_MENU_WIDTH, &text);

        let buttons_list = {
            let stats = hero.character().stats_snapshot();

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
                    let attribute = a.attribute_check.get_value(stats);
                    format!("{} {}:{}", a.caption, a.attribute_check, attribute)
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
        skill: &HeroSkill,
        hero: &Hero,
        app_ctx: &mut AppContext,
    ) -> Option<HeroSkillActionResult> {
        self.tb_description.update(app_ctx);
        let buttons_action = self.buttons_list.update(app_ctx);
        if matches!(buttons_action, ButtonsAction::Clicked) {
            let index = self.buttons_list.index();

            if let Some(selected_action) = skill.actions.get(index) {
                let result =
                    selected_action.execute(hero.character().stats_snapshot(), app_ctx.random());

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
