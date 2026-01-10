pub mod action_result;
pub mod consequence;

use crate::app::event::action::action_result::ActionResult;
use crate::app::game::core::character::character_attribute::CharacterAttribute;
use crate::app::game::core::character::character_stats::CharacterStatsSnapshot;
use crate::app::game::core::level::Level;
use crate::utils::SimpleRand;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[derive(Clone)]
pub struct Action {
    pub caption: &'static str,
    pub attribute_check: Vec<CharacterAttribute>,
    pub success: ActionResult,
    pub partial_success: ActionResult,
    pub failure: ActionResult,
}

impl Action {
    pub fn caption(&self) -> String {
        self.caption.to_string()
    }

    pub fn caption_with_attribute_check(&self) -> String {
        if self.attribute_check.is_empty() {
            return self.caption.to_string();
        }

        let check = Self::attribute_check_to_string(&self.attribute_check[..]);
        format!("{}\n{}", self.caption, check)
    }

    fn attribute_check_to_string(attribute_check: &[CharacterAttribute]) -> String {
        let checks = attribute_check.iter().fold(String::new(), |mut acc, next| {
            acc.push_str("\n ");
            acc.push_str(&next.to_string());
            acc
        });

        format!("Check: {}", checks)
    }

    pub fn attribute_check(&self) -> &[CharacterAttribute] {
        self.attribute_check.as_slice()
    }

    pub fn success(&self) -> &ActionResult {
        &self.success
    }
    pub fn partial_success(&self) -> &ActionResult {
        &self.partial_success
    }
    pub fn failure(&self) -> &ActionResult {
        &self.failure
    }

    pub fn execute(
        &self,
        character: CharacterStatsSnapshot,
        difficulty: Level,
        rand: &mut SimpleRand,
    ) -> ActionResult {
        if self.attribute_check.is_empty() {
            return self.success.clone();
        }

        // success check
        let mut rolls = 0;
        for attribute in self.attribute_check.iter() {
            rolls += attribute.roll(character, rand);
        }

        let expected_success_rolls = difficulty;
        if rolls >= expected_success_rolls.value() as i32 {
            println!(
                "Executed Success: {} >= {:?}",
                rolls, expected_success_rolls
            );
            return self.success.clone();
        }

        // partial success check
        if !self.partial_success.is_none() {
            let partial_success_roll = rand.toss_coin();
            if partial_success_roll {
                println!("Executed Partial Success");
                return self.partial_success.clone();
            }
        }

        if !self.failure.is_none() {
            return self.failure.clone();
        }

        // it shouldn't happen ever
        self.success.clone()
    }
}
