use crate::app::game::character::character_state::CharacterStateSnapshot;
use crate::app::game::character::character_stats::CharacterStatsSnapshot;
use crate::app::game::mission::main_menu::{
    MENU_LINE_HEIGHT, MENU_MARGIN_X, MENU_MARGIN_Y,
};
use crate::utils::ThatIsFine;
use alloc::format;
use pd::graphics::api::Cache;
use pd::graphics::Graphics;

pub(super) fn draw_hp(
    gfx: &mut Graphics<Cache>,
    line: &mut LineGen,
    state: CharacterStateSnapshot,
    stats: CharacterStatsSnapshot,
) {
    let hp = format!("HP: {}/{}", state.hp, stats.max_hp);
    gfx.draw_text(hp, MENU_MARGIN_X, line.next()).fine();
}

pub(super) fn draw_stats(
    gfx: &mut Graphics<Cache>,
    line: &mut LineGen,
    stats: CharacterStatsSnapshot,
) {
    draw_stat(gfx, line, stats.str, "STR");
    draw_stat(gfx, line, stats.agl, "AGL");
    draw_stat(gfx, line, stats.int, "INT");
    draw_stat(gfx, line, stats.sta, "STA");
    draw_stat(gfx, line, stats.lck, "LCK");

    fn draw_stat(gfx: &mut Graphics<Cache>, line: &mut LineGen, stat: i32, name: &'static str) {
        let text = format!("{}: {}", name, stat);
        gfx.draw_text(text, MENU_MARGIN_X, line.next()).fine();
    }
}

pub(super) struct LineGen(i32);

impl Default for LineGen {
    fn default() -> Self {
        Self(MENU_MARGIN_Y)
    }
}

impl LineGen {
    pub fn next(&mut self) -> i32 {
        let y = self.0;
        self.0 += MENU_LINE_HEIGHT;
        y
    }
}
