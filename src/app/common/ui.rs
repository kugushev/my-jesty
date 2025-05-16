use crate::app::common::v_screen::{SCREEN_HEIGHT_I32, SCREEN_WIDTH_I32};
use alloc::ffi::NulError;
use pd::graphics::api::Cache;
use pd::graphics::color::Color;
use pd::graphics::Graphics;

pub mod buttons_list;
pub mod text_box;

pub const UI_MARGIN_X: i32 = 32;
pub const UI_MARGIN_Y: i32 = 32;
pub const UI_PADDING_Y: i32 = 4;
// hardcode from current
pub const UI_LINE_HEIGHT: i32 = 20;
pub const UI_FOOTER_Y: i32 = SCREEN_HEIGHT_I32 - (UI_LINE_HEIGHT + UI_PADDING_Y);

pub struct LineGen(i32);

impl Default for LineGen {
    fn default() -> Self {
        Self(UI_MARGIN_Y)
    }
}

impl LineGen {
    pub fn new(start: i32) -> Self {
        Self(start)
    }

    pub fn next(&mut self) -> i32 {
        let y = self.0;
        self.0 += UI_LINE_HEIGHT;
        y
    }

    pub fn line_height() -> i32 {
        UI_LINE_HEIGHT
    }
}

pub fn draw_navigation_tips(gfx: &mut Graphics<Cache>, draw_back: bool) -> Result<(), NulError> {
    const PADDING_X: i32 = 4;
    if draw_back {
        gfx.draw_text("Ⓑ", PADDING_X, UI_FOOTER_Y)?;
    }

    let start_text = "Ⓐ";
    let start_text_width = gfx.get_text_width(start_text, None, 0)?;
    gfx.draw_text(
        start_text,
        SCREEN_WIDTH_I32 - start_text_width - PADDING_X,
        UI_FOOTER_Y,
    )?;
    Ok(())
}

pub fn clear_screen() {
    let gfx = Graphics::Default();
    gfx.clear(Color::WHITE);
}

// Font Symbols
// 円	    16
// �		15
// Ⓑ		18
// Ⓐ		18
// 🌐		15
// ›		9
// ▸		8
// 😃		20
// 🙂		20
// 😎		20
// 😂		20
// 😅		20
// 😬		20
// 😺		20
// ❤️		20
// 👍		20
// 👎		20
// 🟨		20
// ⊙		18
// 🔒		20
// 🎣		20
// ✛		18
// ⬆️		18
// ➡️		18
// ⬇️		18
// ⬅️		18
// 🅿️		20
