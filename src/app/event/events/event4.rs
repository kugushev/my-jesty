
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence::*;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use alloc::string::ToString;
use alloc::vec;


pub fn event4() -> Event {
    Event {
  caption: "Goblin Reinforcements",
  description: "You hear scrambling noises; more goblins approach quickly to reinforce fallen allies.",
  actions: vec![
            Action {
      caption: "Prepare swiftly for an ambush",
      attribute_check: vec![
        LCK,
        AGL
      ],
      success: ActionResult::Result {
        label: "Your swift reaction puts you at an advantage, repelling goblins easily.",
        consequences: vec![
          BonusToAllAGL,
          LvlUpAll
        ]
      },
      partial_success: ActionResult::Result {
        label: "Caught partially unprepared, you win the fight with minor injuries.",
        consequences: vec![
          BonusToHeroAGL,
          SmallDamageToAll
        ]
      },
      failure: ActionResult::Result {
        label: "Surprised and unprepared, you suffer heavy casualties repelling the attack.",
        consequences: vec![
          MediumDamageToAll,
          TraumaToAllAGL
        ]
      }
    }
  ]
}
}