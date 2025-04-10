
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence::*;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use alloc::string::ToString;
use alloc::vec;


pub fn event1() -> Event {
    Event {
  caption: "Goblin's Hidden Stash",
  description: "As the dust settles, a suspicious wooden floorboard partially lifted catches your attention. Perhaps the goblins were hiding something beneath.",
  actions: vec![
            Action {
      caption: "Inspect under the floorboard carefully",
      attribute_check: vec![
        INT,
        AGL
      ],
      success: ActionResult::Result {
        label: "With precision and awareness, you uncover a small bounty hidden by the goblins.",
        consequences: vec![
          CoupleOfPotionsToHero,
          BonusToHeroINT
        ]
      },
      partial_success: ActionResult::Result {
        label: "You hastily uncover the stash, grabbing part of it but scraping your hand in the process.",
        consequences: vec![
          OnePotionToHero,
          SmallDamageToHero
        ]
      },
      failure: ActionResult::Result {
        label: "You trigger a hidden goblin trap, injuring yourself severely with sharp spikes.",
        consequences: vec![
          CriticalDamageToHero
        ]
      }
    },
            Action {
      caption: "Rip open the floor with brute force",
      attribute_check: vec![
        STR
      ],
      success: ActionResult::Result {
        label: "Powerfully ripping the board open, you reveal the entire goblin stash intact. You feel innately stronger.",
        consequences: vec![
          DoubleBonusToHeroSTR,
          CoupleOfPotionsToHero
        ]
      },
      partial_success: ActionResult::Result {
        label: "You tear the floor open but damage some hidden items. Splinters injure your hand slightly.",
        consequences: vec![
          BonusToHeroSTR,
          SmallDamageToHero
        ]
      },
      failure: ActionResult::Result {
        label: "Your careless brute force triggers a hidden trap, severely hurting you.",
        consequences: vec![
          CriticalDamageToHero,
          TraumaToHeroSTR
        ]
      }
    },
            Action {
      caption: "Forget the stash, it's probably nothing valuable",
      attribute_check: vec![],
      success: ActionResult::Result {
        label: "You decide against wasting time on the suspicious plank and move on.",
        consequences: vec![]
      },
      partial_success: ActionResult::None,
      failure: ActionResult::None
    },
            Action {
      caption: "Burn the hidden stash without checking",
      attribute_check: vec![],
      success: ActionResult::Result {
        label: "You decide it's safer to destroy anything suspicious. It's satisfying even if nothing was gained.",
        consequences: vec![]
      },
      partial_success: ActionResult::None,
      failure: ActionResult::None
    }
  ]
}
}