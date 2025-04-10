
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
          success: "You manage to deftly uncover the hidden goodies without triggering any traps.",
          partial_success: "You find useful potions, but trigger a small trap.",
          failure: "A concealed trap triggers and hurts you badly."
        },
        Action {
          caption: "Smash the cache open",
          attribute_check: vec![
            STR
          ],
          success: "You violently open the cache, grabbing its valuables.",
          partial_success: "The cache breaks along with some potions, slightly hurting you.",
          failure: "You damage the potions and hurt yourself badly."
        },
        Action {
          caption: "Take cache back to town intact",
          attribute_check: vec![
            STR,
            STA
          ],
          success: "You deliver the stolen goods to the villagers, earning their honest appreciation.",
          partial_success: "It's heavy! You manage to deliver some of the cache contents back to town but hurt yourself in the process.",
          failure: "You drop the cache, breaking everything inside and hurting yourself."
        },
        Action {
          caption: "Ignore the cache and move on",
          attribute_check: vec![],
          success: "You decide it's not worth the effort and move ahead.",
          partial_success: "",
          failure: ""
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
          success: "You safely rescue a thankful villager, who shares medicinal aid.",
          partial_success: "You free the villager, but strain yourself while doing so.",
          failure: "You badly injure yourself while opening the barrel."
        },
        Action {
          caption: "Break barrel forcefully",
          attribute_check: vec![
            STR
          ],
          success: "The barrel opens easily and the grateful villager rewards you with gifts.",
          partial_success: "You rescue the villager but also hurt yourself.",
          failure: "The barrel breaks and injures you badly, and angers the villager."
        },
        Action {
          caption: "Carry barrel back intact",
          attribute_check: vec![
            STR,
            STA
          ],
          success: "You deliver the barrel safely, villagers reward your heroic efforts.",
          partial_success: "You strain yourself but manage to return safely to town, earning gratitude.",
          failure: "You trip and drop barrel, hurt yourself and anger villagers."
        },
        Action {
          caption: "Ignore suspicious barrel",
          attribute_check: vec![],
          success: "You ignore the sounds and move away, better not risk it.",
          partial_success: "",
          failure: ""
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
          success: "You find valuable items hidden among ruins.",
          partial_success: "You locate something useful but hurt yourself on sharp debris.",
          failure: "Your search yields only injuries from sharp metal scraps."
        },
        Action {
          caption: "Quickly scan area and move on",
          attribute_check: vec![],
          success: "You gather nothing of interest and waste no more time.",
          partial_success: "",
          failure: ""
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
          success: "You find an intact weapon, boosting combat morale.",
          partial_success: "Weapons are usable but damaged, minor scratches sustained.",
          failure: "Weapons crumble as you handle them, injuring yourself."
        },
        Action {
          caption: "Ignore the goblin clutter",
          attribute_check: vec![],
          success: "You rightly avoid wasting time on useless junk.",
          partial_success: "",
          failure: ""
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
          success: "It miraculously revitalizes you!",
          partial_success: "It tastes awful but revitalizes slightly.",
          failure: "You become violently ill immediately!"
        },
        Action {
          caption: "Decide wisely to not drink it",
          attribute_check: vec![],
          success: "You step away, suspecting only bad things from it.",
          partial_success: "",
          failure: ""
        }
      ]
    }
  ]
}
}