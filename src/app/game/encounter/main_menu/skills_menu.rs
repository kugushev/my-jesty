use crate::app::app_context::AppContext;
use crate::app::common::ui::buttons_list::{ButtonsAction, ButtonsList};
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{draw_navigation_tips, UI_LINE_HEIGHT, UI_MARGIN_X, UI_MARGIN_Y};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::skills::Skills;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::rc::Rc;
use alloc::string::ToString;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::cell::RefCell;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapDrawMode, BitmapDrawModeExt, BitmapFlip, BitmapFlipExt};

pub(super) struct SkillsMenu {
    skills: Rc<Vec<SkillView>>,
    background: Rc<Bitmap<bitmap::api::Cache>>,
    // background_right: Rc<Bitmap<bitmap::api::Cache>>,
    selector: Rc<RefCell<ButtonsList>>,
    description: Rc<RefCell<TextBox>>,
}

const PAGE_WIDTH: i32 = SCREEN_WIDTH_I32 / 2 - 2 * UI_MARGIN_X;

impl SkillsMenu {
    pub(super) fn new(game_ctx: &mut GameContext, heroes: &Heroes) -> SkillsMenu {
        let background = Rc::new(
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperHalf")
                .expect("papyrusPaperHalf"),
        );

        let mut skills = vec![];
        for conjuration in game_ctx.skills().conjurations() {
            let view = SkillView::Conjuration {
                name: conjuration.name(),
                description: conjuration.description(),
            };
            skills.push(view);
        }
        for hero in heroes.heroes() {
            for skill in hero.character().stats().borrow().feats().skills() {
                let view = SkillView::HeroSkill {
                    name: skill.name,
                    description: skill.description,
                    hero_id: hero.id(),
                    is_available: !hero.character().state().is_dying(),
                };
                skills.push(view);
            }
        }

        let buttons = skills
            .iter()
            .map(|skill| skill.name().to_string())
            .collect();
        let selector = ButtonsList::new(
            buttons,
            UI_MARGIN_X,
            UI_MARGIN_Y,
            PAGE_WIDTH,
            SCREEN_HEIGHT_I32 - 2 * UI_MARGIN_Y,
        );

        let description = get_description_view(&selector, &skills)
            .unwrap_or_else(|| TextBox::new(PAGE_WIDTH, "..."));

        Self {
            background,
            selector: Rc::new(RefCell::new(selector)),
            description: Rc::new(RefCell::new(description)),
            skills: Rc::new(skills),
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) {
        let buttons_action = self.selector.borrow_mut().update(app_ctx);
        match buttons_action {
            ButtonsAction::None => {}
            ButtonsAction::Changed => {
                if let Some(new_description) =
                    get_description_view(&self.selector.borrow(), &self.skills)
                {
                    self.description.replace(new_description);
                }
            }
            ButtonsAction::Clicked => {
                // todo: close and add "current Skill" to player
            }
        }

        self.description.borrow_mut().update(app_ctx);

        let background = self.background.clone();
        let selector = self.selector.clone();
        let description = self.description.clone();
        let skills = self.skills.clone();
        app_ctx.gfx().defer(move |gfx| {
            gfx.clear(Color::WHITE.into());

            let mut selector_ref = selector.borrow_mut();
            selector_ref.draw(gfx);
            let selected_skill = selector_ref.index();

            const SEPARATOR: i32 = 200;
            const LEFT_X: i32 = SEPARATOR + UI_MARGIN_X;

            const DESCRIPTION_Y: i32 = UI_MARGIN_Y + 5 * UI_LINE_HEIGHT;
            const BORDER_HEIGHT_BOTTOM: i32 = 10;
            description.borrow_mut().draw_and_clean_topdown(
                LEFT_X,
                DESCRIPTION_Y,
                SCREEN_HEIGHT_I32 - DESCRIPTION_Y - BORDER_HEIGHT_BOTTOM,
                gfx,
            );

            if let Some(skill) = skills.get(selected_skill) {
                match skill {
                    SkillView::Conjuration { name, .. } => {
                        gfx.draw_text("Conjuration", LEFT_X, UI_MARGIN_Y).fine();
                        gfx.draw_text(name, LEFT_X, UI_MARGIN_Y + UI_LINE_HEIGHT)
                            .fine();
                    }
                    SkillView::HeroSkill {
                        name,
                        hero_id,
                        is_available,
                        ..
                    } => {
                        gfx.draw_text("Hero Skill", LEFT_X, UI_MARGIN_Y).fine();
                        gfx.draw_text(name, LEFT_X, UI_MARGIN_Y + UI_LINE_HEIGHT)
                            .fine();
                        let by = format!("By '{}'", hero_id.name());
                        gfx.draw_text(&by, LEFT_X, UI_MARGIN_Y + 2 * UI_LINE_HEIGHT)
                            .fine();

                        if !is_available {
                            gfx.draw_text(
                                "Unavailable! Hero is dead.",
                                LEFT_X,
                                UI_MARGIN_Y + 3 * UI_LINE_HEIGHT,
                            )
                            .fine();
                        }
                    }
                }
            }

            // draw background
            let previous = gfx.set_draw_mode(BitmapDrawMode::WhiteTransparent);
            gfx.draw(background.as_ref(), 0, 0, BitmapFlip::Unflipped);
            gfx.draw(background.as_ref(), SEPARATOR, 0, BitmapFlip::Unflipped);
            let _ = gfx.set_draw_mode(previous);

            draw_navigation_tips(gfx, true).fine();
        });
    }
}

fn get_description_view(selector: &ButtonsList, skills: &Vec<SkillView>) -> Option<TextBox> {
    let selected = skills.get(selector.index())?;
    Some(TextBox::new(PAGE_WIDTH, selected.description()))
}

enum SkillView {
    Conjuration {
        name: &'static str,
        description: &'static str,
    },
    HeroSkill {
        name: &'static str,
        description: &'static str,
        hero_id: HeroID,
        is_available: bool,
    },
}

impl SkillView {
    fn name(&self) -> &str {
        match self {
            SkillView::Conjuration { name, .. } => name,
            SkillView::HeroSkill { name, .. } => name,
        }
    }

    fn description(&self) -> &str {
        match self {
            SkillView::Conjuration { description, .. } => description,
            SkillView::HeroSkill { description, .. } => description,
        }
    }
}
