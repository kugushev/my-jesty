pub mod action_result;
pub mod consequence;

use crate::app::event::action::action_result::ActionResult;
use crate::app::game::core::character::character_attribute::CharacterAttribute;
use crate::app::game::core::character::character_stats::CharacterStatsSnapshot;
use crate::utils::SimpleRand;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[derive(Clone)]
pub struct Action {
    pub caption: &'static str,
    pub attribute_check: Vec<CharacterAttribute>,
    pub success: &'static str,
    pub partial_success: &'static str,
    pub failure: &'static str,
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
    pub fn success(&self) -> &'static str {
        &self.success
    }
    pub fn partial_success(&self) -> &'static str {
        &self.partial_success
    }

    pub fn failure(&self) -> &'static str {
        &self.failure
    }

    pub fn execute(
        &self,
        character: CharacterStatsSnapshot,
        rand: &mut SimpleRand,
    ) -> ActionResult {
        if self.attribute_check.is_empty() {
            return ActionResult::success(&self.success, rand);
        }

        // success check
        let mut result = 0;
        for attribute in self.attribute_check.iter() {
            let rolls = attribute.get_value(character);
            for _ in 0..rolls {
                let roll = rand.next_range(0, 2);
                println!("Roll {}: {}", attribute, roll);
                result += roll;
            }
        }

        let expected_success_rolls = character.level;
        if result >= expected_success_rolls.value() as i32 {
            println!("Executed Success: {} >= {:?}", result, expected_success_rolls);
            return ActionResult::success(&self.success, rand);
        }

        // partial success check
        if !self.partial_success.is_empty() {
            let partial_success_roll = rand.next_range(0, 2);
            if partial_success_roll == 1 {
                println!("Executed Partial Success");
                return ActionResult::partial_success(&self.partial_success, rand);
            }
        }

        // failure
        if !self.failure.is_empty() {
            println!("Executed Failure");
            return ActionResult::failure(&self.failure, rand);
        }

        // 0_o
        println!("Executed Success, but it shouldn't happened");
        ActionResult::success(&self.success, rand)
    }
}
