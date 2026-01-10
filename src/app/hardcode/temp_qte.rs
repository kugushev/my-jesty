use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::character::character_attribute::CharacterAttribute::LCK;
use crate::utils::SimpleRand;
use alloc::vec;

pub const LUCKY_STRIKE: &'static str = "Lucky Strike";
pub const LUCKY_STRIKE_S: &'static str = "The lucky strike was a really lucky strike";
pub const LUCKY_STRIKE_PS: &'static str =
    "One the one hand you did what you wanted, but got negative consequences";

pub fn temp_qte(rand: &mut SimpleRand) -> Event {
    Event {
        caption: LUCKY_STRIKE,
        description: "Heroes uses their unity power and...",
        actions: vec![Action {
            caption: "Make a lucky strike",
            attribute_check: vec![LCK],
            success: success(LUCKY_STRIKE_S, rand),
            partial_success: partial_success(LUCKY_STRIKE_PS, rand),
            failure: failure("That was failure", rand),
        }],
    }
}

fn success(label: &'static str, rand: &mut SimpleRand) -> ActionResult {
    let mut consequences = if rand.toss_coin() {
        vec![
            Consequence::random_positive_tier1(rand),
            Consequence::random_positive_tier1(rand),
        ]
    } else {
        vec![Consequence::random_positive_tier2(rand)]
    };

    if label == LUCKY_STRIKE_S {
        consequences = vec![Consequence::random_battle(rand)];
    }
    ActionResult {
        label,
        consequences,
    }
}

fn partial_success(label: &'static str, rand: &mut SimpleRand) -> ActionResult {
    let mut consequences = vec![
        Consequence::random_positive_tier1(rand),
        Consequence::random_negative_tier1(rand),
    ];

    if label == LUCKY_STRIKE_PS {
        consequences = vec![
            Consequence::random_battle(rand),
            Consequence::random_negative_tier1(rand),
        ];
    }
    ActionResult {
        label,
        consequences,
    }
}

fn failure(label: &'static str, rand: &mut SimpleRand) -> ActionResult {
    let consequences = if rand.toss_coin() {
        vec![
            Consequence::random_negative_tier1(rand),
            Consequence::random_negative_tier1(rand),
        ]
    } else {
        vec![Consequence::random_negative_tier2(rand)]
    };
    ActionResult {
        label,
        consequences,
    }
}
