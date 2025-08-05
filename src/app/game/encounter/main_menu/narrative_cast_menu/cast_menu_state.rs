use crate::app::app_context::AppContext;
use crate::app::game::core::magic::narrative_spell::{NarrativeSpell, SpellActionResult};
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::encounter::main_menu::narrative_cast_menu::cast_menu_results::CastMenuResults;
use crate::app::game::encounter::main_menu::narrative_cast_menu::cast_menu_select_action::CastMenuSelectAction;
use crate::app::game::encounter::spells::spell_state_ref::SpellStateRef;
use crate::app::game::encounter::spells::{CastsHand, Spells};
use crate::app::game::game_context::GameContext;
use crate::utils::SimpleRand;
use pd::graphics::api::Cache;
use pd::graphics::Graphics;

pub(super) enum CastMenuState {
    SelectAction(CastMenuSelectAction),
    Results(CastMenuResults),
}

impl CastMenuState {
    pub fn select_action(skill: &NarrativeSpell, random: &mut SimpleRand) -> CastMenuState {
        CastMenuState::SelectAction(CastMenuSelectAction::new(skill, random))
    }

    pub fn results(result: Option<&SpellActionResult>) -> CastMenuState {
        CastMenuState::Results(CastMenuResults::new(result))
    }

    pub(super) fn update(
        &mut self,
        spell_ref: &SpellStateRef,
        hand: CastsHand,
        casts: &mut Spells,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
        enc_ctx: &mut EncounterContext,
    ) -> Option<CastMenuState> {
        match self {
            CastMenuState::SelectAction(obj) => {
                let result = obj.update(spell_ref, app_ctx, game_ctx);
                if let Some(result) = result {
                    let state = CastMenuState::results(Some(&result));
                    casts.defer_execution(result.clone(), hand);
                    return Some(state);
                }
            }
            CastMenuState::Results(obj) => {
                if obj.update(app_ctx) {
                    enc_ctx.open_menu(MainMenuIntent::BackToGame);
                }
            }
        }

        None
    }

    pub(super) fn draw(&mut self, gfx: &mut Graphics<Cache>) {
        match self {
            CastMenuState::SelectAction(obj) => obj.draw(gfx),
            CastMenuState::Results(obj) => obj.draw(gfx),
        }
    }
}
