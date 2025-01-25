use crate::app::app_context::AppContext;
use crate::app::app_state::AppStateIntent;
use crate::utils::ThatIsFine;
use alloc::format;
use alloc::string::String;
use core::ffi::c_float;
use pd::controls::buttons::PDButtonsExt;
use pd::display;
use pd::display::Display;
use pd::graphics::api::Cache;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{
    bitmap, BitmapDrawMode, BitmapDrawModeExt, BitmapFlip, BitmapFlipExt, Graphics,
};
use pd::sprite::{update_and_draw_sprites, Sprite};

pub struct Home {
    background: Sprite,
    display: Display<display::api::Cache>,
    selected_button: i8,
}

const BUTTONS_COUNT: i8 = 3;

impl Drop for Home {
    fn drop(&mut self) {
        self.background.remove();
    }
}

impl Home {
    pub(super) fn new() -> Self {
        let display = Display::new();

        let home_bitmap = Bitmap::<bitmap::api::Cache>::load("assets/img/background/home.png")
            .expect("Missing home.png");
        let (home_width, _) = home_bitmap.size();

        let background = Sprite::new();

        background.set_draw_mode(BitmapDrawMode::Copy);
        background.set_image(&home_bitmap, BitmapFlip::Unflipped);
        background.move_to(
            (display.width() / 2 - (display.width() - home_width) / 2) as c_float,
            (display.height() / 2) as c_float,
        );
        background.add();

        Self {
            background,
            display,
            selected_button: 0,
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext) {
        self.handle_input(app_ctx);
        self.draw();
    }

    fn handle_input(&mut self, app_ctx: &mut AppContext) {
        let tracker = app_ctx.buttons_tracker();

        if tracker.a().pressed_this_frame() {
            app_ctx.open_scene(AppStateIntent::Game);
        } else if tracker.up().pressed_this_frame() {
            self.selected_button = self.selected_button - 1;
            if self.selected_button < 0 {
                self.selected_button = BUTTONS_COUNT - 1;
            }
        } else if tracker.down().pressed_this_frame() {
            self.selected_button = self.selected_button + 1;
            if self.selected_button >= BUTTONS_COUNT {
                self.selected_button = 0;
            }
        }
    }

    fn draw(&mut self) {
        let gfx = Graphics::Cached();

        update_and_draw_sprites();

        for i in 0..BUTTONS_COUNT {
            const STEP: i32 = 30;
            self.draw_button(
                &gfx,
                STEP + (STEP * (i as i32)),
                format!("New Game {}", i + 1),
                i == self.selected_button,
            );
        }
    }

    fn draw_button(&self, gfx: &Graphics<Cache>, start_y: i32, text: String, is_selected: bool) {
        let button_width = 100;
        let button_height = 20;
        let padding = 10;
        let margin_x = 5;
        let margin_y = 2;
        let start_x = self.display.width() - button_width - padding;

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
}
