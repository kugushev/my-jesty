pub mod text_box;

pub const UI_MARGIN_X: i32 = 32;
pub const UI_MARGIN_Y: i32 = 32;
pub const UI_PADDING_Y: i32 = 4;
pub const UI_LINE_HEIGHT: i32 = 16;

pub struct LineGen(i32);

impl Default for LineGen {
    fn default() -> Self {
        Self(UI_MARGIN_Y)
    }
}

impl LineGen {
    pub fn next(&mut self) -> i32 {
        let y = self.0;
        self.0 += UI_LINE_HEIGHT;
        y
    }
}

// Font Symbols
// 円	    16
// �		15
// Ⓐ		18
// Ⓑ		18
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
