use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::character::character_attribute::CharacterAttribute::LCK;
use alloc::vec;

pub const LUCKY_STRIKE: &'static str = "Lucky Strike";
pub const LUCKY_STRIKE_S: &'static str = "The lucky strike was a really lucky strike";
pub const LUCKY_STRIKE_PS: &'static str =
    "One the one hand you did what you wanted, but got negative consequences";

pub fn temp_qte() -> Event {
    Event {
        caption: LUCKY_STRIKE,
        description: "Heroes uses their unity power and...",
        actions: vec![Action {
            caption: "Make a lucky strike",
            attribute_check: vec![LCK],
            success: LUCKY_STRIKE_S,
            partial_success: LUCKY_STRIKE_PS,
            failure: "That was failure",
        }],
    }
}
