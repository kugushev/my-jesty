use crate::app::app_context::AppContext;
use crate::app::common::ui::LineGen;
use crate::app::game::common::character::character_state::CharacterStateSnapshot;
use crate::app::game::common::character::character_stats::CharacterStatsSnapshot;
use crate::app::game::common::heroes_info::hero_id::HeroID;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::heroes::Heroes;
use crate::app::game::mission::main_menu::common::{draw_hp, draw_stats};
use crate::app::game::mission::main_menu::MENU_MARGIN_X;
use crate::utils::ThatIsFine;
use alloc::format;
use alloc::rc::Rc;
use pd::graphics::bitmap::Bitmap;
use pd::graphics::color::Color;
use pd::graphics::{bitmap, BitmapFlip, BitmapFlipExt};

pub(super) struct HeroInfo {
    hero_id: HeroID,
    state: CharacterStateSnapshot,
    stats: CharacterStatsSnapshot,
    background: Rc<Bitmap<bitmap::api::Cache>>,
}

impl HeroInfo {
    pub(super) fn new(
        hero_id: HeroID,
        state: CharacterStateSnapshot,
        stats: CharacterStatsSnapshot,
    ) -> HeroInfo {
        let background =
            Bitmap::<bitmap::api::Cache>::load("assets/img/background/papyrusPaperHorizontal")
                .expect("papyrusPaper");

        Self {
            hero_id,
            state,
            stats,
            background: Rc::new(background),
        }
    }

    pub(super) fn update(
        &mut self,
        _player_squad: &mut Heroes,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) {
        let id = self.hero_id;
        let state = self.state;
        let stats = self.stats;
        let background = self.background.clone();
        app_ctx.gfx().defer(move |gfx| {
            gfx.clear(Color::WHITE.into());

            gfx.draw(background.as_ref(), 0, 0, BitmapFlip::Unflipped);

            let mut line = LineGen::default();
            gfx.draw_text(id.name(), MENU_MARGIN_X, line.next()).fine();
            gfx.draw_text(
                format!("Class: {}", state.class),
                MENU_MARGIN_X,
                line.next(),
            )
            .fine();
            gfx.draw_text(
                format!("Level: {}", stats.level),
                MENU_MARGIN_X,
                line.next(),
            )
            .fine();
            draw_hp(gfx, &mut line, state, stats);
            draw_stats(gfx, &mut line, stats);
        });
    }
}
