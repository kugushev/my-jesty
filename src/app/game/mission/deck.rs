use crate::app::app_context::AppContext;
use crate::app::game::game_context::GameContext;
use crate::utils::ThatIsFine;
use alloc::vec;
use alloc::vec::Vec;
use core::ffi::c_int;
use pd::graphics::color::Color;
use pd::graphics::text::{load_font, Font};
use pd::graphics::Graphics;
use pd::menu::error::ApiError;
use pd::menu::kind::Simple;
use pd::menu::{MenuItem, SimpleMenuItem};
use pd::sys::ffi::{LCD_COLUMNS, LCD_ROWS};

pub(super) struct Deck {
    cards: Vec<SimpleMenuItem<i32>>,
    font: Font,
}
impl Default for Deck {
    fn default() -> Self {
        const FONT_PATH: &'static str = "/System/Fonts/Asheville-Sans-14-Bold.pft";
        let font = load_font(FONT_PATH).unwrap();
        Self {
            cards: Vec::new(),
            font,
        }
    }
}

impl Deck {
    pub(super) fn on_pause(&self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        let graphics = Graphics::Cached();
        graphics.clear(Color::WHITE);

        const TEXT_HEIGHT: i32 = 16;
        let mut y = 20;
        graphics.set_font(&self.font);
        for card in &self.cards {

            graphics.draw_text(card.title(), 0, y).fine();

            y += TEXT_HEIGHT * 2;
        }

        // Get width (screen-size) of text
        // const LABEL: &str = "Use System Menu";
        // const INITIAL_X: u32 = LCD_COLUMNS / 2;
        // const INITIAL_Y: u32 = (LCD_ROWS - TEXT_HEIGHT) / 2;
        // const TEXT_HEIGHT: u32 = 16;
        //
        // let font = Default::default();
        // let text_width = graphics.get_text_width(LABEL, font, 0);
        // match text_width {
        //     Ok(text_width) => {
        //         graphics
        //             .draw_text(LABEL, 0, INITIAL_Y.try_into().unwrap())
        //             .fine();
        //     }
        //     Err(err) => {
        //         println!("Null error: {}", err);
        //     }
        // }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, game_ctx: &mut GameContext) {
        if self.cards.is_empty() {
            self.setup_skill("R:Heal Trick");
            self.setup_skill("W:Respite");
            self.setup_skill("M:Magic Heal");
        }

        let mut to_delete = vec![];
        let mut i = 0;
        for card in &mut self.cards {
            if let Some(user_data) = card.get_userdata() {
                if *user_data <= 0 {
                    to_delete.push(i);
                }
            }
            i += 1;
        }
        for index in to_delete {
            self.cards.remove(index);
        }
    }

    fn setup_skill(&mut self, name: &str) {
        let card1 = SimpleMenuItem::new(
            name,
            Some(|ud| {
                println!("Skill {}", ud);
                *ud -= 1;
            }),
            5,
        );
        match card1 {
            Ok(card) => {
                self.cards.push(card);
            }
            Err(err) => {
                println!("{}", err)
            }
        }
    }
}
