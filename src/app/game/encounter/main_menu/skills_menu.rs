use crate::app::app_context::AppContext;
use crate::app::common::ui::buttons_list::ButtonsList;
use crate::app::common::ui::text_box::TextBox;
use crate::app::common::ui::{draw_navigation_tips, UI_LINE_HEIGHT, UI_MARGIN_X, UI_MARGIN_Y};
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::core::skills::Skills;
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::rc::Rc;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::RefCell;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapDrawMode, BitmapDrawModeExt, BitmapFlip, BitmapFlipExt};
use crate::app::game::core::heroes_info::hero_id::HeroID;

pub(super) struct SkillsMenu {
    skills: Rc<Vec<SkillView>>,
    background: Rc<Bitmap<bitmap::api::Cache>>,
    // background_right: Rc<Bitmap<bitmap::api::Cache>>,
    selector: Rc<RefCell<ButtonsList>>,
    description: Rc<RefCell<TextBox>>,
}

impl SkillsMenu {
    pub(super) fn new(game_ctx: &mut GameContext) -> SkillsMenu {
        let background = Rc::new(
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperHalf")
                .expect("papyrusPaperHalf"),
        );

        // let background_right = Rc::new(
        //     Bitmap::<bitmap::api::Cache>::load(
        //         "assets/img/background/papyrusPaperHorizontalShort3p4",
        //     )
        //     .expect("papyrusPaperHorizontalShort3p4"),
        // );

        // todo: идея - скиллы-перки сделать как в pathfinder
        // есть пассивные и активные
        // т.е. у мага только активные
        // а у ополченца - только пассивки. Он сам неплохо наваливает, зато маг дает кучу возможностей "по всей карте"

        let mut skills = vec![];

        for conjuration in game_ctx.skills().conjurations() {
            let view = SkillView::Conjuration {
                name: conjuration.name(),
                description: conjuration.description(),
            };
            skills.push(view);
        }

        for (id, hero) in game_ctx.heroes().heroes() {

            hero.stats().level()

        }

        const WIDTH: i32 = SCREEN_WIDTH_I32 / 2 - 2 * UI_MARGIN_X;

        let selector = ButtonsList::new(buttons, UI_MARGIN_X, UI_MARGIN_Y, WIDTH);
        let description = TextBox::new(WIDTH, "Very very serious magic \n Really, fear me!!!");

        Self {
            background,
            selector: Rc::new(RefCell::new(selector)),
            description: Rc::new(RefCell::new(description)),
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) {
        self.selector.borrow_mut().update(app_ctx);
        self.description.borrow_mut().update(app_ctx);

        let background = self.background.clone();
        let selector = self.selector.clone();
        let description = self.description.clone();
        app_ctx.gfx().defer(move |gfx| {
            gfx.clear(Color::WHITE.into());

            selector.borrow_mut().draw(gfx);

            const SEPARATOR: i32 = 200;
            const LEFT_X: i32 = SEPARATOR + UI_MARGIN_X;

            description.borrow_mut().draw_and_clean_topdown(
                LEFT_X,
                UI_MARGIN_Y + 3 * UI_LINE_HEIGHT,
                SCREEN_HEIGHT_I32 - 2 * UI_MARGIN_Y,
                gfx,
            );

            gfx.draw_text("Skill: 'Fireball'", LEFT_X, UI_MARGIN_Y)
                .fine();
            gfx.draw_text("By 'Spelly'", LEFT_X, UI_MARGIN_Y + UI_LINE_HEIGHT)
                .fine();

            // draw background
            let previous = gfx.set_draw_mode(BitmapDrawMode::WhiteTransparent);
            gfx.draw(background.as_ref(), 0, 0, BitmapFlip::Unflipped);
            gfx.draw(background.as_ref(), SEPARATOR, 0, BitmapFlip::Unflipped);
            let _ = gfx.set_draw_mode(previous);

            draw_navigation_tips(gfx, true).fine();
        });
    }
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
    }
}
