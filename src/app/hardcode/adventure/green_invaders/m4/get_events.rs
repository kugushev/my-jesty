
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
      caption: "The Knight Captain's Forgotten Banner",
      description: "After defeating the Dark Knights, you notice one of their intricate battle banners abandoned behind the debris.",
      actions: vec![
        Action {
          caption: "Examine the banner carefully for hidden clues",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: "You find secret stitched-in commands leading to a hidden weapons cache nearby.",
          partial_success: "You decode part of the message, locating a small stash—but trigger a minor trap.",
          failure: "You misunderstand the cryptic text, triggering a magical glyph that scorches you painfully."
        },
        Action {
          caption: "Take the banner back as a trophy",
          attribute_check: vec![
            STR,
            STA
          ],
          success: "You proudly carry back the banner intact, impressing the locals who reward your valor.",
          partial_success: "The banner is heavier than it looks; you tire yourself slightly, but the villagers appreciate your effort.",
          failure: "You strain your muscles, stumbling awkwardly. The villagers are quietly amused at your misfortune."
        },
        Action {
          caption: "Ignore the banner and move along",
          attribute_check: vec![],
          success: "Deciding banners aren’t your thing, you walk away unaffected.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Destroy the banner symbolically",
          attribute_check: vec![
            STR
          ],
          success: "With a mighty blow you shred the banner, inspiring courage and determination among your comrades.",
          partial_success: "The tough fabric resists your strike somewhat, slightly embarrassing you.",
          failure: "You miss disastrously, tearing your sleeve instead."
        }
      ]
    },
    Event {
      caption: "Captured Peasants",
      description: "You discover a cage full of terrified, dirty peasants the Dark Knights left behind.",
      actions: vec![
        Action {
          caption: "Skillfully unlock cage’s locks",
          attribute_check: vec![
            INT,
            AGL
          ],
          success: "You elegantly free the peasants without harm, enhancing your reputation.",
          partial_success: "You manage to open the lock but accidentally injure your hand slightly.",
          failure: "Your lockpicking attempt fails miserably, triggering a painful magical countermeasure."
        },
        Action {
          caption: "Break cage door with brute strength",
          attribute_check: vec![
            STR
          ],
          success: "The door explodes open impressively, peasants cheer your strength!",
          partial_success: "You free the peasants but mildly strain your muscles in the effort.",
          failure: "Your shoulder collides painfully against hardened iron bars, injuring you."
        },
        Action {
          caption: "Take the cage with peasants intact to town",
          attribute_check: vec![
            STR,
            STA
          ],
          success: "Your Herculean effort impresses all; you deliver peasants safely with grateful thanks from all around.",
          partial_success: "Struggling a bit, you carry it partway before loosening the door enough for peasants to escape safely.",
          failure: "You stumble embarrassingly; cage falls, breaks open harshly hurting you and upsetting the peasants."
        },
        Action {
          caption: "Decide peasant affairs aren't your business",
          attribute_check: vec![],
          success: "You ignore their pleading eyes, coldly moving onward unaffected.",
          partial_success: "",
          failure: ""
        }
      ]
    },
    Event {
      caption: "The Dark Knight’s Fallen Mount",
      description: "An impressive armored warhorse lies wounded, abandoned by its defeated rider.",
      actions: vec![
        Action {
          caption: "Attempt to calm and heal the horse",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: "Your skills soothe and mend the beast, gaining you a powerful new ally.",
          partial_success: "You patch its wounds cautiously; it rises and limps away, leaving a token of its allegiance behind.",
          failure: "Startled, the horse kicks wildly, hurting you badly."
        },
        Action {
          caption: "Loot the extravagant horse armor",
          attribute_check: vec![
            AGL,
            LCK
          ],
          success: "You successfully strip valuable armor without protest, gaining rich materials.",
          partial_success: "You remove valuable pieces but bruise yourself in the struggle.",
          failure: "The horse thrashes, seriously injuring you and destroying the armor."
        },
        Action {
          caption: "Ignore the injured animal",
          attribute_check: vec![],
          success: "You grimly ignore the horse; nature will decide its fate.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Grant the injured horse mercy",
          attribute_check: vec![
            STR
          ],
          success: "With solemn dignity, you end its suffering swiftly.",
          partial_success: "You complete the task, though the distressing deed leaves you shaken and slightly weakened.",
          failure: "Your hesitation prolongs the suffering, badly disturbing your morale."
        }
      ]
    },
    Event {
      caption: "Forgotten Knightly Documents",
      description: "Scattered parchments stamped with elaborate seals lay discarded. Perhaps they hold value or secrets.",
      actions: vec![
        Action {
          caption: "Carefully decipher the contents",
          attribute_check: vec![
            INT
          ],
          success: "You uncover strategic secrets which empower your next moves.",
          partial_success: "The parchments are dense—only half-useful but still insightful enough, though you strain your eyes enormously.",
          failure: "You exhaust yourself trying to read convoluted prose, gaining nothing but a headache."
        },
        Action {
          caption: "Pocket papers without reading",
          attribute_check: vec![],
          success: "You save them, hoping someone else might find value in the scribbles later.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Burn the pompous parchments immediately",
          attribute_check: vec![
            LCK
          ],
          success: "Watching them burn grants unexpected resolve and inspiration.",
          partial_success: "Burning parchment yields satisfaction, though smoke slightly irritates your eyes.",
          failure: "Uncontrolled flames surprise you, leaving you with minor burns."
        },
        Action {
          caption: "Leave papers untouched",
          attribute_check: vec![],
          success: "You decide better things await your exploration elsewhere.",
          partial_success: "",
          failure: ""
        }
      ]
    },
    Event {
      caption: "Wounded Dark Knight Survivor",
      description: "Hidden behind rubble, a badly wounded—but living—Dark Knight feebly groans, holding his wounds.",
      actions: vec![
        Action {
          caption: "Offer medical aid compassionately",
          attribute_check: vec![
            INT,
            STA
          ],
          success: "The knight gratefully accepts your aid, revealing useful insider knowledge.",
          partial_success: "You save the knight, though you slightly strain yourself and gain minimal recognition.",
          failure: "In panic, the Knight lashes out, severely injuring you in his delirium."
        },
        Action {
          caption: "Quickly search Knight for valuables",
          attribute_check: vec![
            AGL,
            LCK
          ],
          success: "You skillfully pluck valuables from him without resistance.",
          partial_success: "You grab a piece of jewelry but the knight struggles weakly, bruising you lightly.",
          failure: "The dying knight's sudden flailing sharply injures you."
        },
        Action {
          caption: "Coldly finish the knight off",
          attribute_check: vec![],
          success: "Mercilessly, you end his misery and swiftly leave unaffected.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Leave the knight to his fate",
          attribute_check: vec![],
          success: "You quietly move along, uncaring of his plight.",
          partial_success: "",
          failure: ""
        }
      ]
    }
  ]
}
}