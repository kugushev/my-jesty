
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
      caption: "Scattered Goblin Loot",
      description: "The defeated Goblins dropped loot bags. They could hold treasures or traps.",
      actions: vec![
        Action {
          caption: "Carefully inspect loot bags",
          attribute_check: vec![
            INT,
            AGL
          ],
          success: "You skillfully avoid triggers, discovering useful items.",
          partial_success: "You gain some treasure but accidentally trigger a minor trap causing slight injury.",
          failure: "A concealed trap springs, causing significant injury and scattered loot."
        },
        Action {
          caption: "Kick open the bags forcefully",
          attribute_check: vec![
            STR
          ],
          success: "You boldly scatter the loot without harm. Useful goods revealed!",
          partial_success: "The force reveals some useful items, but also injures you slightly.",
          failure: "The loot bag explodes violently, seriously injuring you."
        },
        Action {
          caption: "Ignore the suspicious loot bags",
          attribute_check: vec![],
          success: "You decide caution is wise and pass by unharmed.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Collect bags to examine later",
          attribute_check: vec![
            STA
          ],
          success: "You successfully gather loot safely for later investigation.",
          partial_success: "You manage to carry most of the loot but strain yourself slightly.",
          failure: "You drop the loot, scattering potentially valuable items and injuring yourself."
        }
      ]
    },
    Event {
      caption: "Goblin Secret Passage",
      description: "Upon clearing the area, you spot an odd, makeshift entrance, half-hidden by junk and debris.",
      actions: vec![
        Action {
          caption: "Carefully move debris aside",
          attribute_check: vec![
            AGL,
            LCK
          ],
          success: "You quietly uncover a safe hidden passageway leading to minor supplies!",
          partial_success: "You make noise and expose minimal loot, attracting minor injury from fallen debris.",
          failure: "An improvised trap triggers, inflicting significant injury."
        },
        Action {
          caption: "Force your way through by brute strength",
          attribute_check: vec![
            STR
          ],
          success: "Your strength reveals a hidden chamber filled with useful weapons!",
          partial_success: "The entrance yields, but you injure yourself slightly amidst the wreckage.",
          failure: "The structure collapses on you, inflicting serious damage."
        },
        Action {
          caption: "Study the entrance and surroundings",
          attribute_check: vec![
            INT
          ],
          success: "Insightful investigation reveals a concealed switch unlocking the area safely.",
          partial_success: "Your observations yield minimal clues, injuring yourself lightly during tests.",
          failure: "Misjudging the structure leads to a painful injury as debris falls."
        },
        Action {
          caption: "Walk away, sensing danger",
          attribute_check: vec![],
          success: "You wisely decide this is not worth the risk.",
          partial_success: "",
          failure: ""
        }
      ]
    },
    Event {
      caption: "Hidden Goblin Survivor",
      description: "As silence settles, slight rustling emerges from under wooden planks—a hidden survivor perhaps?",
      actions: vec![
        Action {
          caption: "Swiftly lift the planks away",
          attribute_check: vec![
            STR,
            AGL
          ],
          success: "You uncover a small Goblin begging for mercy, handing you valuable intel in gratitude.",
          partial_success: "You free the Goblin, who aggressively attempts escape, slightly injuring you.",
          failure: "The panicked Goblin leaps out fiercely stabbing you before fleeing."
        },
        Action {
          caption: "Calmly persuade whoever is under there",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: "The scared Goblin emerges peacefully, providing precious hidden treasure locations.",
          partial_success: "The Goblin cautiously emerges but distrusts you, providing minimal information.",
          failure: "The Goblin screams, spooking you and causing slight injuries in chaos."
        },
        Action {
          caption: "Leave the noise alone",
          attribute_check: vec![],
          success: "Better safe than dealing with panicking Goblins. You leave peacefully.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Burn the hiding spot",
          attribute_check: vec![
            INT
          ],
          success: "You eliminate a hidden Goblin without trouble, the area is secure.",
          partial_success: "The Goblin escapes panicked, slightly harming you in the escape.",
          failure: "Fire spreads rapidly, injuring you significantly."
        }
      ]
    },
    Event {
      caption: "Suspicious Goblin Idol",
      description: "You stumble across a primitive Goblin idol resting atop makeshift altar, possibly cursed—or blessed?",
      actions: vec![
        Action {
          caption: "Examine cautiously from a safe distance",
          attribute_check: vec![
            INT
          ],
          success: "Your assessment reveals hidden gems in the idol without triggering any curses.",
          partial_success: "You misjudge slightly, triggering minor magical backlash, lightly injuring you.",
          failure: "Misinterpretation causes a magical trap to explode, seriously hurting you."
        },
        Action {
          caption: "Boldly seize the idol",
          attribute_check: vec![
            LCK
          ],
          success: "Fortune favors you! The idol radiates positivity, revitalizing you.",
          partial_success: "You grasp the idol, experiencing mixed blessings causing brief dizziness.",
          failure: "A strong curse kicks in, immediately harming you."
        },
        Action {
          caption: "Destroy idol from distance",
          attribute_check: vec![
            AGL
          ],
          success: "Idol shatters harmlessly, dropping useful materials.",
          partial_success: "You succeed but a minor magical spark damages you lightly.",
          failure: "The idol violently explodes, heavily injuring you."
        },
        Action {
          caption: "Leave idol untouched",
          attribute_check: vec![],
          success: "You deem it safer to not meddle in Goblin superstitions.",
          partial_success: "",
          failure: ""
        }
      ]
    },
    Event {
      caption: "Forgotten Prisoners",
      description: "Ragged cages hold Moruvian prisoners, overlooked amidst battle.",
      actions: vec![
        Action {
          caption: "Quickly and efficiently unlock cages",
          attribute_check: vec![
            AGL,
            INT
          ],
          success: "Grateful prisoners reward your deeds promptly.",
          partial_success: "Rescue succeeds, but you injure your hand on rusty locks.",
          failure: "Mishandling triggers hidden trap, injuring yourself badly."
        },
        Action {
          caption: "Smash cages open forcefully",
          attribute_check: vec![
            STR
          ],
          success: "The prisoners rush out joyfully, blessing your strength with gratitude and useful help.",
          partial_success: "You break cages open, but prisoners rush out in panic, injuring you slightly.",
          failure: "Prisoners injure you badly in panic, failing rescue entirely."
        },
        Action {
          caption: "Prioritize other matters and leave prisoners temporarily",
          attribute_check: vec![],
          success: "You leave prisoners behind for now, hoping others can handle this matter.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Investigate surroundings first",
          attribute_check: vec![
            INT
          ],
          success: "You discover concealed mechanism, releasing prisoners without danger.",
          partial_success: "You spot a mechanism but injure yourself slightly operating it.",
          failure: "Mechanism traps you painfully, causing severe injury."
        }
      ]
    }
  ]
}
}