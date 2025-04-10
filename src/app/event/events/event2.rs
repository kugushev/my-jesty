
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence::*;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use alloc::string::ToString;
use alloc::vec;


pub fn event2() -> Event {
    Event {
  caption: "Farmer Elden's Gratitude",
  description: "Farmer Elden emerges from hiding, deeply grateful for your bravery and aid.",
  actions: vec![
            Action {
      caption: "Humbly accept his gratitude",
      attribute_check: vec![],
      success: ActionResult::Result {
        label: "Touched by your humility, Elden gives you healing potions as tokens of gratitude.",
        consequences: vec![
          OnePotionToAll
        ]
      },
      partial_success: ActionResult::None,
      failure: ActionResult::None
    },
            Action {
      caption: "Ask Farmer Elden for stronger rewards",
      attribute_check: vec![
        INT,
        LCK
      ],
      success: ActionResult::Result {
        label: "Your persuasive request convinces Elden to give the party further aid.",
        consequences: vec![
          CoupleOfPotionsToHero,
          BonusToHeroLCK
        ]
      },
      partial_success: ActionResult::Result {
        label: "Reluctantly, Elden allows you a single potion, but he clearly feels uneasy about your request.",
        consequences: vec![
          OnePotionToHero,
          TraumaToHeroLCK
        ]
      },
      failure: ActionResult::Result {
        label: "Insulted by your greed, Elden asks you to leave his barn at once, chastising your manners.",
        consequences: vec![
          TraumaToAllLCK
        ]
      }
    }
  ]
}
}