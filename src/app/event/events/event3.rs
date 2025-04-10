
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence::*;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use alloc::string::ToString;
use alloc::vec;


pub fn event3() -> Event {
    Event {
  caption: "Lingering Goblin",
  description: "Just as you believe the barn is cleared, you notice one cowardly goblin desperately hiding behind a haystack.",
  actions: vec![
            Action {
      caption: "Quickly strike down the goblin",
      attribute_check: vec![
        AGL
      ],
      success: ActionResult::Result {
        label: "Your swift strike dispatches the last goblin effortlessly, boosting your confidence.",
        consequences: vec![
          LvlUpHero
        ]
      },
      partial_success: ActionResult::Result {
        label: "You defeat the goblin but sustain a small scratch.",
        consequences: vec![
          SmallDamageToHero
        ]
      },
      failure: ActionResult::Result {
        label: "You charge carelessly, allowing the goblin an opening to deliver a sudden blow.",
        consequences: vec![
          MediumDamageToHero
        ]
      }
    },
            Action {
      caption: "Let the goblin flee",
      attribute_check: vec![],
      success: ActionResult::Result {
        label: "You decide the goblin isn’t worth the trouble and let him flee, ending the conflict peacefully.",
        consequences: vec![]
      },
      partial_success: ActionResult::None,
      failure: ActionResult::None
    }
  ]
}
}