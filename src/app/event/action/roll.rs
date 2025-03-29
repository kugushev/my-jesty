use crate::app::event::action::attribute_requirements::RollRequirements;
use crate::utils::SimpleRand;
use Roll::*;

#[derive(Copy, Clone)]
pub enum Roll {
    Success,
    PartialSuccess,
    Failure,
}

impl Roll {
    pub fn roll(
        expected: &Option<RollRequirements>,
        actual: i32,
        rand: &mut SimpleRand,
    ) -> Option<Roll> {
        if let Some(expected) = expected {
            let roll = actual + rand.next_range(0, 6) + 1;
            if roll >= expected.success {
                println!("Roll Success {} >= {}", roll, expected.success);
                Some(Success)
            } else if roll >= expected.partial_success {
                println!(
                    "Roll Partial Success {} >= {}",
                    roll, expected.partial_success
                );
                Some(PartialSuccess)
            } else {
                println!(
                    "Roll Failure Success {} < {}",
                    roll, expected.partial_success
                );
                Some(Failure)
            }
        } else {
            None
        }
    }

    pub fn merge(self, other: Roll) -> Roll {
        match (self, other) {
            (Failure, _) => Failure,
            (_, Failure) => Failure,
            (PartialSuccess, _) => PartialSuccess,
            (_, PartialSuccess) => PartialSuccess,
            (Success, Success) => Success,
        }
    }
}
