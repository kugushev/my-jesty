
use crate::app::event::action::action_result::ActionResult;
use crate::app::event::action::consequence::Consequence::*;
use crate::app::event::action::Action;
use crate::app::event::events::Events;
use crate::app::event::Event;
use crate::app::game::core::character::character_attribute::CharacterAttribute::*;
use alloc::vec;

pub fn get_events() -> Events {
    Events {
  events: vec![
    Event {
      caption: "Hidden Goblin Cache",
      description: "Behind barrels sits a shabby-looking stash the Goblins were using to hide stolen goods.",
      actions: vec![
        Action {
          caption: "Carefully search the cache",
          attribute_check: vec![
            AGL,
            LCK
          ],
          success: ActionResult::Result {
            label: "You manage to deftly uncover the hidden goodies without triggering any traps.",
            consequences: vec![
              CoupleOfPotionsToHero,
              BonusToHeroLCK
            ]
          },
          partial_success: ActionResult::Result {
            label: "You find useful potions, but trigger a small trap.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "A concealed trap triggers and hurts you badly.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Smash the cache open",
          attribute_check: vec![
            STR
          ],
          success: ActionResult::Result {
            label: "You violently open the cache, grabbing its valuables.",
            consequences: vec![
              OnePotionToAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "The cache breaks along with some potions, slightly hurting you.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "You damage the potions and hurt yourself badly.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Take cache back to town intact",
          attribute_check: vec![
            STR,
            STA
          ],
          success: ActionResult::Result {
            label: "You deliver the stolen goods to the villagers, earning their honest appreciation.",
            consequences: vec![
              HealAll,
              BonusToHeroSTA
            ]
          },
          partial_success: ActionResult::Result {
            label: "It's heavy! You manage to deliver some of the cache contents back to town but hurt yourself in the process.",
            consequences: vec![
              SmallDamageToHero,
              LvlUpHero
            ]
          },
          failure: ActionResult::Result {
            label: "You drop the cache, breaking everything inside and hurting yourself.",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroSTA
            ]
          }
        },
        Action {
          caption: "Ignore the cache and move on",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You decide it's not worth the effort and move ahead.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Survivor in the Barrel",
      description: "You listen carefully and discover that one of the barrels is moving and muffled cries are inside.",
      actions: vec![
        Action {
          caption: "Carefully open barrel",
          attribute_check: vec![
            INT
          ],
          success: ActionResult::Result {
            label: "You safely rescue a thankful villager, who shares medicinal aid.",
            consequences: vec![
              OnePotionToHero,
              LvlUpHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You free the villager, but strain yourself while doing so.",
            consequences: vec![
              OnePotionToHero,
              TraumaToHeroSTR
            ]
          },
          failure: ActionResult::Result {
            label: "You badly injure yourself while opening the barrel.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Break barrel forcefully",
          attribute_check: vec![
            STR
          ],
          success: ActionResult::Result {
            label: "The barrel opens easily and the grateful villager rewards you with gifts.",
            consequences: vec![
              CoupleOfPotionsToHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You rescue the villager but also hurt yourself.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "The barrel breaks and injures you badly, and angers the villager.",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroLCK
            ]
          }
        },
        Action {
          caption: "Carry barrel back intact",
          attribute_check: vec![
            STR,
            STA
          ],
          success: ActionResult::Result {
            label: "You deliver the barrel safely, villagers reward your heroic efforts.",
            consequences: vec![
              HealAll,
              OnePotionToAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "You strain yourself but manage to return safely to town, earning gratitude.",
            consequences: vec![
              SmallDamageToHero,
              LvlUpHero
            ]
          },
          failure: ActionResult::Result {
            label: "You trip and drop barrel, hurt yourself and anger villagers.",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroAGL
            ]
          }
        },
        Action {
          caption: "Ignore suspicious barrel",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You ignore the sounds and move away, better not risk it.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Chaotic Marketplace Remains",
      description: "The Goblins have left a mess in the marketplace. Scattered goods might hide something valuable.",
      actions: vec![
        Action {
          caption: "Thoroughly search the ruined marketplace",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: ActionResult::Result {
            label: "You find valuable items hidden among ruins.",
            consequences: vec![
              OnePotionToAll,
              BonusToHeroINT
            ]
          },
          partial_success: ActionResult::Result {
            label: "You locate something useful but hurt yourself on sharp debris.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Your search yields only injuries from sharp metal scraps.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Quickly scan area and move on",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You gather nothing of interest and waste no more time.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Abandoned Goblin Weaponry",
      description: "The Goblins left behind some crude but possibly useful weapons.",
      actions: vec![
        Action {
          caption: "Inspect the weapons carefully",
          attribute_check: vec![
            INT
          ],
          success: ActionResult::Result {
            label: "You find an intact weapon, boosting combat morale.",
            consequences: vec![
              BonusToAllSTR
            ]
          },
          partial_success: ActionResult::Result {
            label: "Weapons are usable but damaged, minor scratches sustained.",
            consequences: vec![
              BonusToHeroSTR,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Weapons crumble as you handle them, injuring yourself.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Ignore the goblin clutter",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You rightly avoid wasting time on useless junk.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Strange Goblin Brew",
      description: "On the ground lies spilled strange-smelling brew, possibly Goblin-made.",
      actions: vec![
        Action {
          caption: "Taste it bravely",
          attribute_check: vec![
            STA,
            LCK
          ],
          success: ActionResult::Result {
            label: "It miraculously revitalizes you!",
            consequences: vec![
              HealAll,
              BonusToHeroSTA
            ]
          },
          partial_success: ActionResult::Result {
            label: "It tastes awful but revitalizes slightly.",
            consequences: vec![
              HealHero,
              TraumaToHeroINT
            ]
          },
          failure: ActionResult::Result {
            label: "You become violently ill immediately!",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroSTA
            ]
          }
        },
        Action {
          caption: "Decide wisely to not drink it",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You step away, suspecting only bad things from it.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    }
  ]
}
}