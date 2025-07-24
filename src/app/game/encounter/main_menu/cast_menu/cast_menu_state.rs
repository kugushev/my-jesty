use crate::app::app_context::AppContext;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::skills::hero_skill::{HeroSkill, HeroSkillActionResult};
use crate::app::game::encounter::casts::Casts;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::heroes::hero::Hero;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::cast_menu::cast_menu_results::CastMenuResults;
use crate::app::game::encounter::main_menu::cast_menu::cast_menu_select_action::CastMenuSelectAction;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use pd::graphics::api::Cache;
use pd::graphics::Graphics;
use crate::utils::SimpleRand;

pub(super) enum CastMenuState {
    SelectAction(CastMenuSelectAction),
    Results(CastMenuResults),
}

impl CastMenuState {
    pub fn select_action(skill: &HeroSkill, hero: &Hero, random: &mut SimpleRand) -> CastMenuState {
        CastMenuState::SelectAction(CastMenuSelectAction::new(skill, hero, random))
    }

    pub fn results(result: Option<&HeroSkillActionResult>) -> CastMenuState {
        CastMenuState::Results(CastMenuResults::new(result))
    }

    pub(super) fn update(
        &mut self,
        skill: &HeroSkill,
        hero_id: HeroID,
        casts: &mut Casts,
        heroes: &mut Heroes,
        app_ctx: &mut AppContext,
        enc_ctx: &mut EncounterContext,
    ) -> Option<CastMenuState> {
        let selected = match heroes.find(hero_id) {
            None => {
                println!("Unable to find hero with id {:?}", hero_id);
                enc_ctx.open_menu(MainMenuIntent::BackToGame);
                return None;
            }
            Some(h) => h,
        };

        match self {
            CastMenuState::SelectAction(obj) => {
                let result = obj.update(skill, selected, app_ctx);
                if let Some(result) = result {
                    let state = CastMenuState::results(Some(&result));
                    casts.defer_execution(result.clone(), hero_id);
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
