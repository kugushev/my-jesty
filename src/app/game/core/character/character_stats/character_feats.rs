use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::core::level::Level;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::utils::SimpleRand;

pub struct CharacterFeats {
}

impl CharacterFeats {
    pub(super) fn new(_class: CharacterClass, _random: &mut SimpleRand) -> Self {
        Self {

        }
    }

    pub(crate) fn level_up(
        &mut self,
        _random: &mut SimpleRand,
        _new_level: Level,
        _enc_ctx: &mut EncounterContext,
    ) {

    }
}
