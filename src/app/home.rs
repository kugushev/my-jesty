use crate::app::app_context::AppContext;
use crate::app::app_state::AppStateIntent;
use crate::app::campaign::adventure::Adventure;
use crate::app::campaign::Campaign;
use crate::app::common::ui::buttons_list::ButtonsList;
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::event::Event;
use crate::app::game::core::heroes_info::HeroesInfo;
use crate::utils::ThatIsFine;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};
use core::cell::RefCell;
use pd::fs::Fs;
use pd::graphics::api::Cache;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt, Graphics};

pub struct Home {
    background: Rc<Bitmap<bitmap::api::Cache>>,
    buttons_list: Rc<RefCell<ButtonsList>>,
}

impl Home {
    pub(super) fn new() -> Self {
        let home_bitmap = Bitmap::<bitmap::api::Cache>::load("assets/img/background/home")
            .expect("Missing home.png");

        let buttons_list = {
            let buttons = Adventure::all().iter().map(|c| c.to_string()).collect();
            let button_width = 200;
            let padding = 10;
            let start_x = SCREEN_WIDTH_I32 - button_width - padding;
            let start_y = 14;
            ButtonsList::new(buttons, start_x, start_y, button_width)
        };
        Self {
            background: Rc::new(home_bitmap),
            buttons_list: Rc::new(RefCell::new(buttons_list)),
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) {
        let selected = self.buttons_list.borrow_mut().update(app_ctx);
        if let Some(selected) = selected {
            let selected = Adventure::all()[selected];
            match Campaign::load(selected) {
                Some(campaign) => {
                    campaign.validate();

                    let heroes = HeroesInfo::generate(app_ctx.random());
                    app_ctx.open_scene(AppStateIntent::Game(campaign, heroes));
                }
                None => println!("Failed to load campaign!"),
            }
        }

        self.draw(app_ctx);
    }

    fn draw(&mut self, app_ctx: &mut AppContext) {
        let background = Rc::downgrade(&self.background);
        let buttons = self.buttons_list.clone();

        app_ctx.gfx().defer(move |gfx| {
            gfx.clear(Color::WHITE);

            if let Some(background) = background.upgrade() {
                gfx.draw(background.as_ref(), -70, 0, BitmapFlip::Unflipped);
            }

            buttons.borrow().draw(gfx);
            draw_hint(gfx);
        });
    }
}

fn draw_button(gfx: &Graphics<Cache>, start_y: i32, text: String, is_selected: bool) {
    let button_width = 200;
    let button_height = 20;
    let margin_x = 5;
    let margin_y = 2;
    let padding = 10;
    let start_x = SCREEN_WIDTH_I32 - button_width - padding;

    if is_selected {
        gfx.draw_rect(
            start_x,
            start_y,
            button_width,
            button_height,
            Color::BLACK.into(),
        );
    }

    gfx.draw_text(text, start_x + margin_x, start_y + margin_y)
        .fine();
}

fn draw_hint(gfx: &mut Graphics<Cache>) {
    const LINE_HEIGHT: i32 = 20;
    gfx.draw_text(
        "start/continue: Ⓐ",
        SCREEN_WIDTH_I32 - 141,
        SCREEN_HEIGHT_I32 - LINE_HEIGHT * 2,
    )
    .fine();
    gfx.draw_text(
        "start over: Ⓑ",
        SCREEN_WIDTH_I32 - 110,
        SCREEN_HEIGHT_I32 - LINE_HEIGHT,
    )
    .fine();
}
