use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence::*;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use alloc::string::ToString;
use alloc::vec;

pub fn event0() -> Event { 
  Event {
    caption: "Terrified Livestock",
    description: "With the goblins defeated, some cows and chickens are still running wildly inside the barn, causing chaos amidst scattered hay bales and broken equipment.",
    actions: vec![
      Action {
        caption: "Calm the animals gently",
        attribute_check: vec![
          INT,
          LCK
        ],
        success: ActionResult::Result {
          label: "Your gentle demeanor eases the terrified animals, and Farmer Elden gratefully rewards your kindness.",
          consequences: vec![
            OnePotionToAll,
            BonusToAllLCK
          ]
        },
        partial_success: ActionResult::Result {
          label: "You partially calm the animals, though a panicked cow accidentally bumps into you, causing minor harm.",
          consequences: vec![
            OnePotionToHero,
            SmallDamageToHero
          ]
        },
        failure: ActionResult::Result {
          label: "In your attempt to calm the livestock, you cause further panic, and a stampeding cow knocks you over painfully.",
          consequences: vec![
            MediumDamageToHero
          ]
        }
      },
      Action {
        caption: "Scare the animals outside aggressively",
        attribute_check: vec![
          STR,
          AGL
        ],
        success: ActionResult::Result {
          label: "With booming voice and swift movements, you quickly herd the livestock outside, impressing Farmer Elden with your commanding presence.",
          consequences: vec![
            LvlUpHero,
            BonusToHeroSTR
          ]
        },
        partial_success: ActionResult::Result {
          label: "Though effective at first, you slip on scattered hay, bruising yourself slightly.",
          consequences: vec![
            LvlUpHero,
            SmallDamageToHero
          ]
        },
        failure: ActionResult::Result {
          label: "Your aggressive approach backfires horribly, leading animals to trample you and your team.",
          consequences: vec![
            MediumDamageToAll
          ]
        }
      },
      Action {
        caption: "Leave livestock as they are; they'll calm down eventually",
        attribute_check: vec![],
        success: ActionResult::Result {
          label: "You leave the animals alone, deciding they’ll quiet themselves soon enough. Nothing further happens.",
          consequences: vec![]
        },
        partial_success: ActionResult::None,
        failure: ActionResult::None
      },
      Action {
        caption: "Quickly grab eggs scattered by frightened chickens",
        attribute_check: vec![
          AGL
        ],
        success: ActionResult::Result {
          label: "You expertly gather freshly laid eggs and manage to secure a special hidden potion among them.",
          consequences: vec![
            CoupleOfPotionsToHero,
            BonusToHeroAGL
          ]
        },
        partial_success: ActionResult::Result {
          label: "You grab a few eggs successfully, but accidentally crush some eggs, making a slippery mess you narrowly avoid falling into.",
          consequences: vec![
            OnePotionToHero,
            SmallDamageToHero
          ]
        },
        failure: ActionResult::Result {
          label: "Your rushed movements cause you to slip comically on cracked eggs, hurting yourself embarrassingly.",
          consequences: vec![
            MediumDamageToHero,
            TraumaToHeroAGL
          ]
        }
      }
    ],
  }
}
