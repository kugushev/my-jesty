use crate::app::common::ui::{LineGen, UI_MARGIN_X};
use crate::app::game::core::character::character_state::CharacterStateSnapshot;
use crate::app::game::core::character::character_stats::CharacterStatsSnapshot;
use crate::utils::ThatIsFine;
use alloc::format;
use alloc::rc::Rc;
use pd::graphics::api::Cache;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::{bitmap, Graphics};

pub(super) fn draw_hp(
    gfx: &mut Graphics<Cache>,
    line: &mut LineGen,
    state: CharacterStateSnapshot,
    stats: CharacterStatsSnapshot,
) {
    let hp = format!("HP: {}/{}", state.hp, stats.max_hp);
    gfx.draw_text(hp, UI_MARGIN_X, line.next()).fine();
}

pub(super) fn draw_stats(
    gfx: &mut Graphics<Cache>,
    line: &mut LineGen,
    x: i32,
    stats: CharacterStatsSnapshot,
) {
    draw_stat(gfx, line, x, stats.str, "STR");
    draw_stat(gfx, line, x, stats.agl, "AGL");
    draw_stat(gfx, line, x, stats.int, "INT");
    draw_stat(gfx, line, x, stats.sta, "STA");
    draw_stat(gfx, line, x, stats.lck, "LCK");
    draw_stat(gfx, line, x, stats.acc, "ACC");
    draw_stat(gfx, line, x, stats.evs, "EVS");
    draw_stat(gfx, line, x, stats.wis, "WIS");

    fn draw_stat(gfx: &mut Graphics<Cache>, line: &mut LineGen, x: i32, stat: i32, name: &'static str) {
        let text = format!("{}: {}", name, stat);
        gfx.draw_text(text, x, line.next()).fine();
    }
}

pub(super) fn load_background() -> Rc<Bitmap<bitmap::api::Cache>> {
    let bitmap = Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperHorizontal0")
        .expect("papyrusPaperHorizontal0");
    Rc::new(bitmap)
}
