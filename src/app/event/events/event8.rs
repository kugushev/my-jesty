
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence::*;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use alloc::string::ToString;
use alloc::vec;


pub fn event8() -> Event {
    Event {
  caption: "Lingering Sparks",
  description: "Neglected by goblins, the forge’s embers become unstable, threatening unpredictable sparks.",
  actions: vec![
            Action {
      caption: "Quickly douse the embers",
      attribute_check: vec![
        AGL
      ],
      success: ActionResult::Result {
        label: "You adeptly extinguish the embers, clearing a potential danger.",
        consequences: vec![
          BonusToHeroAGL,
          HealHero
        ]
      },
      partial_success: ActionResult::Result {
        label: "The embers partly burn your hand, but danger is averted.",
        consequences: vec![
          TraumaToHeroAGL,
          SmallDamageToHero
        ]
      },
      failure: ActionResult::Result {
        label: "Sparks burst, causing immediate harm.",
        consequences: vec![
          MediumDamageToAll
        ]
      }
    }
  ]
}
}