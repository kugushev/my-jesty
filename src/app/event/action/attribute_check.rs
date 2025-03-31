use serde::{Deserialize, Serialize};
use crate::app::event::action::attribute_check_result::AttributeCheckResult;
use crate::app::event::action::attribute_requirements::AttributeRequirements;
use crate::app::event::action::roll::Roll;
use crate::app::game::common::character::character_stats::CharacterStatsSnapshot;
use crate::utils::SimpleRand;

#[derive(Clone, Serialize, Deserialize)]
pub struct AttributeCheck {
    requirements: AttributeRequirements,
    success: AttributeCheckResult,
    partial_success: AttributeCheckResult,
    failure: AttributeCheckResult,
}

impl AttributeCheck {
    pub fn new(
        requirements: AttributeRequirements,
        success: AttributeCheckResult,
        partial_success: AttributeCheckResult,
        failure: AttributeCheckResult,
    ) -> Self {
        Self {
            requirements,
            success,
            partial_success,
            failure,
        }
    }

    pub fn requirements(&self) -> &AttributeRequirements {
        &self.requirements
    }

    pub fn execute(
        &self,
        character: CharacterStatsSnapshot,
        rand: &mut SimpleRand,
    ) -> AttributeCheckResult {
        let requirements = &self.requirements;

        let str_roll = Roll::roll(&requirements.str, character.str, rand);
        let agl_roll = Roll::roll(&requirements.agl, character.agl, rand);
        let int_roll = Roll::roll(&requirements.int, character.int, rand);
        let sta_roll = Roll::roll(&requirements.sta, character.sta, rand);
        let lck_roll = Roll::roll(&requirements.lck, character.lck, rand);

        let mut result_roll: Option<Roll> = None;

        merge(str_roll, &mut result_roll);
        merge(agl_roll, &mut result_roll);
        merge(int_roll, &mut result_roll);
        merge(sta_roll, &mut result_roll);
        merge(lck_roll, &mut result_roll);

        if let Some(r) = result_roll {
            match r {
                Roll::Success => self.success.clone(),
                Roll::PartialSuccess => self.partial_success.clone(),
                Roll::Failure => self.failure.clone(),
            }
        } else {
            self.failure.clone()
        }
    }
}

fn merge(roll: Option<Roll>, result: &mut Option<Roll>) {
    if let Some(roll) = roll {
        *result = match result {
            None => Some(roll),
            Some(current) => Some(current.merge(roll)),
        };
    }
}
