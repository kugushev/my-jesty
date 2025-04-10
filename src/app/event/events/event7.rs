
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence::*;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use alloc::string::ToString;
use alloc::vec;


pub fn event7() -> Event {
    Event {
  caption: "Scared Apprentice",
  description: "A terrified blacksmith apprentice emerges from hiding once the goblins are vanquished.",
  actions: vec![
            Action {
      caption: "Comfort and reassure the apprentice",
      attribute_check: vec![
        INT,
        STA
      ],
      success: ActionResult::Result {
        label: "The apprentice thank you and offer precious potions and insights.",
        consequences: vec![
          OnePotionToAll,
          LvlUpHero
        ]
      },
      partial_success: ActionResult::Result {
        label: "You calm him partially, receiving a small gift but causing unease among the team.",
        consequences: vec![
          OnePotionToHero,
          TraumaToAllLCK
        ]
      },
      failure: ActionResult::Result {
        label: "Your awkward approach frightens him more and he drops hot embers, causing minor burns.",
        consequences: vec![
          SmallDamageToAll
        ]
      }
    }
  ]
}
}