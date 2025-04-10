
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence::*;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use alloc::string::ToString;
use alloc::vec;


pub fn event5() -> Event {
    Event {
  caption: "Blacksmith's Hidden Cache",
  description: "Under scattered ashes, a hidden compartment beneath the forge's anvil catches your attention. It seems untouched by the goblin chaos.",
  actions: vec![
            Action {
      caption: "Carefully investigate the compartment",
      attribute_check: vec![
        INT,
        AGL
      ],
      success: ActionResult::Result {
        label: "You skillfully open the hidden compartment without triggering any traps, revealing useful supplies.",
        consequences: vec![
          CoupleOfPotionsToHero,
          BonusToHeroINT
        ]
      },
      partial_success: ActionResult::Result {
        label: "You manage to open the compartment but trip over loose tools, bruising yourself lightly.",
        consequences: vec![
          OnePotionToHero,
          SmallDamageToHero
        ]
      },
      failure: ActionResult::Result {
        label: "The compartment snaps shut suddenly, catching your fingers painfully.",
        consequences: vec![
          MediumDamageToHero,
          TraumaToHeroAGL
        ]
      }
    },
            Action {
      caption: "Smash the compartment forcefully",
      attribute_check: vec![
        STR
      ],
      success: ActionResult::Result {
        label: "With brute force, you crush the compartment open, revealing strong weapons and potions.",
        consequences: vec![
          BonusToHeroSTR,
          OnePotionToAll
        ]
      },
      partial_success: ActionResult::Result {
        label: "You manage to open the compartment roughly, hurting yourself in the process but salvaging some loot.",
        consequences: vec![
          OnePotionToHero,
          MediumDamageToHero
        ]
      },
      failure: ActionResult::Result {
        label: "Your aggressive hit triggers a hidden trap, causing sharp debris to injure you severely.",
        consequences: vec![
          CriticalDamageToHero,
          TraumaToHeroSTR
        ]
      }
    },
            Action {
      caption: "Ignore the compartment and search elsewhere",
      attribute_check: vec![],
      success: ActionResult::Result {
        label: "You leave the mysterious compartment untouched and look around briefly, finding nothing else useful.",
        consequences: vec![]
      },
      partial_success: ActionResult::None,
      failure: ActionResult::None
    },
            Action {
      caption: "Examine the forge for historical clues",
      attribute_check: vec![
        INT,
        LCK
      ],
      success: ActionResult::Result {
        label: "Your thorough inspection reveals insight and valuable notes left by the blacksmith.",
        consequences: vec![
          BonusToAllINT,
          LvlUpHero
        ]
      },
      partial_success: ActionResult::Result {
        label: "You stumble upon old scattered notes but accidentally burn your hand slightly on hot embers.",
        consequences: vec![
          BonusToHeroINT,
          SmallDamageToHero
        ]
      },
      failure: ActionResult::Result {
        label: "As you sift through hot ash cluelessly, you severely burn your hands.",
        consequences: vec![
          MediumDamageToHero,
          TraumaToHeroINT
        ]
      }
    }
  ]
}
}