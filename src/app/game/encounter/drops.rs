use crate::app::app_context::AppContext;
use crate::app::common::lazy_bitmap::LazyBitmap;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::common::v_sprite::VSprite;
use crate::app::game::core::magic::spell::Spell;
use crate::app::game::encounter::cursor::PlayerCursor;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::spells::spells_state::SpellsState;
use crate::app::game::game_context::GameContext;
use crate::utils::SimpleRand;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::format;
use drop_kind::DropKind;
use pd::graphics::BitmapFlipExt;

mod drop;
mod drop_kind;

pub struct Drops {
    id_counter: i32,
    drops: Vec<drop::Drop>,
    bmp_mana: LazyBitmap,
    bmp_power: LazyBitmap,
    bmp_spell: LazyBitmap,
}

impl Default for Drops {
    fn default() -> Self {
        Self {
            id_counter: 0,
            drops: Vec::new(),
            bmp_mana: LazyBitmap::new("assets/img/icons/drop/drop_mana.png".into()),
            bmp_power: LazyBitmap::new("assets/img/icons/drop/drop_power.png".into()),
            bmp_spell: LazyBitmap::new("assets/img/icons/drop/drop_spell.png".into()),
        }
    }
}

impl Drops {
    pub fn update(
        &mut self,
        v_screen: &VScreen,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) {
        for d in &mut self.drops {
            d.update(
                v_screen,
                app_ctx,
                &mut self.bmp_mana,
                &mut self.bmp_power,
                &mut self.bmp_spell,
            );
        }
    }

    pub fn spawn_random_at(&mut self, position: Position, rand: &mut SimpleRand) -> bool {
        // 50% chance to drop
        if !rand.toss_coin() {
            return false;
        }
        let kind = match (rand.toss_coin(), rand.toss_coin()) {
            (true, _) => DropKind::Mana,
            (false, true) => DropKind::Power,
            (false, false) => DropKind::Spell,
        };
        self.spawn(kind, position);
        true
    }

    pub fn spawn(&mut self, kind: DropKind, position: Position) {
        self.id_counter += 1;
        self.drops.push(drop::Drop {
            id: self.id_counter,
            kind,
            position,
            sprite: VSprite::new(position),
        });
    }

    pub fn try_loot(
        &mut self,
        cursor: &PlayerCursor,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext,
    ) -> bool {
        if let Some(index) = self.drops.iter().position(|d| cursor.hit_test(d.position)) {
            let drop = self.drops.remove(index);
            let popup_text = self.apply_drop(&drop, app_ctx, game_ctx, enc_ctx);
            enc_ctx.request_popup(popup_text, cursor.position());
            true
        } else {
            false
        }
    }

    fn apply_drop(
        &mut self,
        drop: &drop::Drop,
        _app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext,
    ) -> String {
        match drop.kind {
            DropKind::Mana => {
                Self::replenish_all_spells(enc_ctx.spells_mut());
                "Mana Boost".to_string()
            }
            DropKind::Power => {
                game_ctx.magic_mut().power_mut().increment();
                "Magic Power +1".to_string()
            }
            DropKind::Spell => {
                let (name, upgraded) =
                    Self::add_random_spell_or_upgrade(game_ctx, enc_ctx.spells_mut());
                if upgraded {
                    format!("{} +1", name)
                } else {
                    format!("Learned {}", name)
                }
            }
        }
    }

    fn replenish_all_spells(spells_state: &mut SpellsState) {
        for s in spells_state.spells().iter() {
            let mut st = s.borrow_mut();
            if let Some(cost) = st.spell().mana_cost() {
                st.add_mana(cost);
            } else {
                // no mana spell: ignore
            }
        }
    }

    fn add_random_spell_or_upgrade<'a>(
        game_ctx: &mut GameContext,
        spells_state: &mut SpellsState,
    ) -> (&'static str, bool) {
        // todo: add spells upgrade
        ("Magic Missile", true)
    }
}
