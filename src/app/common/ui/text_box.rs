use crate::app::app_context::AppContext;
use crate::app::common::ui::UI_LINE_HEIGHT;
use crate::app::common::v_screen::SCREEN_HEIGHT_I32;
use crate::utils::ThatIsFine;
use alloc::ffi::NulError;
use alloc::rc::Rc;
use alloc::string::String;
use core::ffi::{c_float, c_int};
use pd::graphics::api::Cache;
use pd::graphics::color::Color;
use pd::graphics::Graphics;
use pd::{controls, graphics};

pub struct TextBox {
    width: c_int,
    text: Rc<String>,
    lines: i32,
    scroll: c_float,
}

impl TextBox {
    pub fn new(width: c_int, text: &str) -> Self {
        let (multiline, lines) = match multiline_string(text, width) {
            Ok(multiline) => multiline,
            Err(_) => {
                println!("Failed to create multiline string");
                (String::from(text), 1)
            }
        };

        Self {
            width,
            lines,
            text: Rc::new(multiline),
            scroll: 0.0,
        }
    }

    pub fn draw_and_clean_topdown(
        &self,
        x: c_int,
        y: c_int,
        height: c_int,
        gfx: &mut Graphics<Cache>,
    ) {
        // Text Box overflows text, so we need to clean up extra
        self.draw(x, y, height, gfx);
        gfx.fill_rect(x, 0, self.width, y, Color::WHITE.into());
        let bottom_y = y + height;
        gfx.fill_rect(
            x,
            bottom_y,
            self.width,
            SCREEN_HEIGHT_I32 - bottom_y,
            Color::WHITE.into(),
        );
    }

    pub fn draw(&self, x: c_int, y: c_int, height: c_int, gfx: &mut Graphics<Cache>) {
        gfx.fill_rect(x, y, self.width, height, Color::WHITE.into());
        gfx.draw_text(self.text.as_str(), x, y - self.scroll as i32)
            .fine();
    }

    pub fn update(&mut self, _app_ctx: &mut AppContext) {
        let crank = controls::peripherals::Crank::Cached();
        self.scroll += crank.change();

        let max_scroll = self.lines as f32 * UI_LINE_HEIGHT as f32;

        if self.scroll < 0.0 {
            self.scroll = 0.0;
        } else if self.scroll > max_scroll {
            self.scroll = max_scroll;
        }
    }
}

pub fn multiline_string(string: &str, width: i32) -> Result<(String, i32), NulError> {
    let gfx = graphics::Graphics::Cached();
    let mut multiline = String::with_capacity(string.len());
    let mut line = String::with_capacity(width as usize / 5);
    let mut lines = 0;

    for word in string.split(|p| p == ' ') {
        let mut exceed_line = line.clone();
        exceed_line.push_str(word);
        let exceed_line_width = gfx.get_text_width(exceed_line, None, 0)?;
        if exceed_line_width >= width {
            multiline.push_str(line.as_str());
            multiline.push('\n');
            lines += 1;
            line.clear();
        }

        line.push_str(word);
        line.push(' ');
    }

    multiline.push_str(line.as_str());

    lines += string.lines().count() as i32;

    Ok((multiline, lines))
}
