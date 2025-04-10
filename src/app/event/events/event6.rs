
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence::*;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use alloc::string::ToString;
use alloc::vec;


pub fn event6() -> Event {
    Event {
  caption: "Goblin Stash Discovery",
  description: "One goblin's sack catches your eye; stuffed hastily into a corner, something shiny gleams from within.",
  actions: vec![
            Action {
      caption: "Gently open and inspect the sack",
      attribute_check: vec![
        AGL,
        LCK
      ],
      success: ActionResult::Result {
        label: "You deftly avoid harmful spikes hidden inside, extracting potions and trinkets carefully.",
        consequences: vec![
          CoupleOfPotionsToHero,
          BonusToHeroLCK
        ]
      },
      partial_success: ActionResult::Result {
        label: "You get some loot and a minor prick from hidden needles, feeling slightly weaker.",
        consequences: vec![
          OnePotionToHero,
          TraumaToHeroSTA
        ]
      },
      failure: ActionResult::Result {
        label: "Traps trigger violently, seriously injuring your hand and leaving you disoriented.",
        consequences: vec![
          CriticalDamageToHero,
          TraumaToHeroAGL
        ]
      }
    },
            Action {
      caption: "Cut the sack open quickly",
      attribute_check: vec![
        STR
      ],
      success: ActionResult::Result {
        label: "The swift cut reveals useful goods without harm.",
        consequences: vec![
          OnePotionToAll
        ]
      },
      partial_success: ActionResult::Result {
        label: "Your hasty action spills some valuable items but leaves you minorly injured.",
        consequences: vec![
          OnePotionToHero,
          SmallDamageToHero
        ]
      },
      failure: ActionResult::Result {
        label: "A hidden trap erupts sharply, dealing severe damage.",
        consequences: vec![
          MediumDamageToHero
        ]
      }
    },
            Action {
      caption: "Ignore suspicious loot",
      attribute_check: vec![],
      success: ActionResult::Result {
        label: "You wisely leave the suspicious sack and avoid potential harm.",
        consequences: vec![]
      },
      partial_success: ActionResult::None,
      failure: ActionResult::None
    },
            Action {
      caption: "Kick the bag across the forge floor",
      attribute_check: vec![
        STA
      ],
      success: ActionResult::Result {
        label: "The sack tears and useful items scatter safely in sight.",
        consequences: vec![
          OnePotionToHero,
          BonusToHeroSTA
        ]
      },
      partial_success: ActionResult::Result {
        label: "You strain your leg slightly, but manage to get something out anyway.",
        consequences: vec![
          OnePotionToHero,
          SmallDamageToHero,
          TraumaToHeroSTA
        ]
      },
      failure: ActionResult::Result {
        label: "Your kick backfires as hidden spikes pierce your foot severely.",
        consequences: vec![
          CriticalDamageToHero,
          TraumaToHeroAGL
        ]
      }
    }
  ]
}
}