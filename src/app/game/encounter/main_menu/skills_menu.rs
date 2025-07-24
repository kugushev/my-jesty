use crate::app::app_context::AppContext;
use crate::app::common::cooldown::Cooldown;
use crate::app::common::ui::buttons_list::{ButtonsAction, ButtonsList};
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{
    draw_navigation_tips, LineGen, UI_LINE_HEIGHT, UI_MARGIN_X, UI_MARGIN_Y,
};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::skills::conjuration::Conjuration;
use crate::app::game::core::skills::hero_skill::HeroSkill;
use crate::app::game::encounter::casts::skill_to_cast::SkillToCast;
use crate::app::game::encounter::casts::Casts;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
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
                skill: conjuration.clone(),
            };
            skills.push(view);
        }
        for hero in heroes.heroes() {
            for skill in hero.character().stats().borrow().feats().skills() {
                let view = SkillView::HeroSkill {
                    skill: skill.clone(),
                    hero_id: hero.id(),
                    is_available: !hero.character().state().is_dying(),
                    cooldown: hero.skills_cooldown().clone(),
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

    pub(super) fn update(
        &mut self,
        casts: &mut Casts,
        app_ctx: &mut AppContext,
        enc_ctx: &mut EncounterContext,
    ) {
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
                if let Some(selected) = self.skills.get(self.selector.borrow().index()) {
                    let new_current_skill = match selected {
                        SkillView::Conjuration { skill, .. } => {
                            SkillToCast::Conjuration(skill.clone())
                        }
                        SkillView::HeroSkill { skill, hero_id, .. } => {
                            SkillToCast::HeroSkill(skill.clone(), *hero_id)
                        }
                    };

                    casts.set_current_skill(new_current_skill);
                    enc_ctx.open_menu(MainMenuIntent::BackToGame);
                } else {
                    println!("Error: selected skill not found!")
                }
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

            const BORDER_HEIGHT_BOTTOM: i32 = 10;

            if let Some(skill) = skills.get(selected_skill) {
                match skill {
                    SkillView::Conjuration { skill, .. } => {
                        const DESCRIPTION_Y: i32 = UI_MARGIN_Y + 3 * UI_LINE_HEIGHT;
                        description.borrow_mut().draw_and_clean_topdown(
                            LEFT_X,
                            DESCRIPTION_Y,
                            SCREEN_HEIGHT_I32 - DESCRIPTION_Y - BORDER_HEIGHT_BOTTOM,
                            gfx,
                        );

                        gfx.draw_text("Conjuration", LEFT_X, UI_MARGIN_Y).fine();
                        gfx.draw_text(skill.name(), LEFT_X, UI_MARGIN_Y + UI_LINE_HEIGHT)
                            .fine();
                    }
                    SkillView::HeroSkill {
                        skill,
                        hero_id,
                        is_available,
                        cooldown,
                    } => {
                        let mut line_gen = LineGen::new(UI_MARGIN_Y);
                        let caption_y = line_gen.next();
                        let name_y = line_gen.next();
                        let target_y = line_gen.next();
                        let distance_y = line_gen.next();
                        let hero_y = line_gen.next();
                        line_gen.next();
                        let description_y = line_gen.next();

                        description.borrow_mut().draw_and_clean_topdown(
                            LEFT_X,
                            description_y,
                            SCREEN_HEIGHT_I32 - description_y - BORDER_HEIGHT_BOTTOM,
                            gfx,
                        );

                        gfx.draw_text("Hero Skill", LEFT_X, caption_y).fine();
                        gfx.draw_text(skill.name, LEFT_X, name_y).fine();
                        gfx.draw_text(format!("Target: {:?}", skill.target), LEFT_X, target_y)
                            .fine();
                        gfx.draw_text(format!("Distance: {}", skill.distance), LEFT_X, distance_y)
                            .fine();

                        let availability = if *is_available { "" } else { " (Dead)" };
                        let cooldown = if cooldown.is_over() {
                            String::new()
                        } else {
                            format!(" CD:{}s", cooldown.left() as i32)
                        };
                        let by = format!("By '{}'{availability}{cooldown}", hero_id.name());

                        gfx.draw_text(&by, LEFT_X, hero_y).fine();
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
        skill: Conjuration,
    },
    HeroSkill {
        skill: HeroSkill,
        hero_id: HeroID,
        is_available: bool,
        cooldown: Cooldown,
    },
}

impl SkillView {
    fn name(&self) -> &str {
        match self {
            SkillView::Conjuration { skill, .. } => skill.name(),
            SkillView::HeroSkill { skill, .. } => skill.name,
        }
    }

    fn description(&self) -> &str {
        match self {
            SkillView::Conjuration { skill, .. } => skill.description(),
            SkillView::HeroSkill { skill, .. } => skill.description,
        }
    }
}
