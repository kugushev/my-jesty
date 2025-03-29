use crate::app::app_context::AppContext;
use crate::app::app_state::AppStateIntent;
use crate::app::common::ui::buttons_list::ButtonsList;
use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use crate::app::game::common::heroes_info::HeroesInfo;
use crate::app::home::campaigns_registry::CampaignsRegistry;
use crate::utils::ThatIsFine;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use core::cell::RefCell;
use pd::graphics::api::Cache;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt, Graphics};

mod campaigns_registry;

pub struct Home {
    background: Rc<Bitmap<bitmap::api::Cache>>,
    buttons_list: Rc<RefCell<ButtonsList>>,
    campaigns_registry: CampaignsRegistry,
}

impl Home {
    pub(super) fn new() -> Self {
        let home_bitmap = Bitmap::<bitmap::api::Cache>::load("assets/img/background/home")
            .expect("Missing home.png");

        let campaigns = CampaignsRegistry::default();

        let buttons_list = {
            let buttons = campaigns
                .campaigns()
                .iter()
                .map(|c| c.name.to_string())
                .collect();
            let button_width = 200;
            let padding = 10;
            let start_x = SCREEN_WIDTH_I32 - button_width - padding;
            let start_y = 14;
            ButtonsList::new(buttons, start_x, start_y, button_width)
        };
        Self {
            background: Rc::new(home_bitmap),
            buttons_list: Rc::new(RefCell::new(buttons_list)),
            campaigns_registry: campaigns,
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) {
        let selected = self.buttons_list.borrow_mut().update(app_ctx);
        if let Some(selected) = selected {
            let selected = self.campaigns_registry.campaigns()[selected].clone();
            let heroes = HeroesInfo::generate(app_ctx.random());
            app_ctx.open_scene(AppStateIntent::Game(selected, heroes));
        }

        self.draw(app_ctx);
    }

    // fn handle_input(&mut self, app_ctx: &mut AppContext) {
    //     let tracker = app_ctx.buttons_tracker();
    //
    //     if tracker.a().pressed_this_frame() {
    //         let selected =
    //             self.campaigns_registry.campaigns()[self.selected_button as usize].clone();
    //
    //         let heroes = HeroesInfo::generate(app_ctx.random());
    //         app_ctx.open_scene(AppStateIntent::Game(selected, heroes));
    //     } else if tracker.up().pressed_this_frame() {
    //         self.selected_button = self.selected_button - 1;
    //         if self.selected_button < 0 {
    //             self.selected_button = self.campaigns_registry.campaigns().len() as i32 - 1;
    //         }
    //     } else if tracker.down().pressed_this_frame() {
    //         self.selected_button = self.selected_button + 1;
    //         if self.selected_button >= self.campaigns_registry.campaigns().len() as i32 {
    //             self.selected_button = 0;
    //         }
    //     }
    // }

    fn draw(&mut self, app_ctx: &mut AppContext) {
        let background = Rc::downgrade(&self.background);
        let buttons = self.buttons_list.clone();

        app_ctx.gfx().defer(move |gfx| {
            gfx.clear(Color::WHITE);

            if let Some(background) = background.upgrade() {
                gfx.draw(background.as_ref(), -70, 0, BitmapFlip::Unflipped);
            }

            buttons.borrow().draw(gfx);

            // let mut i = 0;
            // for campaign in campaigns.campaigns() {
            //     const MARGIN: i32 = 14;
            //     const STEP: i32 = 30;
            //     draw_button(
            //         gfx,
            //         MARGIN + (STEP * (i as i32)),
            //         campaign.name.to_string(),
            //         i == buttons,
            //     );
            //     i += 1;
            // }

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
