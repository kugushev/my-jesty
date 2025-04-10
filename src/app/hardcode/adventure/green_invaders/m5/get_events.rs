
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
      caption: "Forgotten Orc War Chest",
      description: "Amid the aftermath lies a heavy war chest left by the fleeing Orcs, marked ominously with crude symbols.",
      actions: vec![
        Action {
          caption: "Carefully check chest for traps",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: "You discover and safely disarm hidden traps, retrieving valuable loot!",
          partial_success: "You disarm the main trap but miss a smaller one, suffering minor injuries.",
          failure: "You trigger a fiery trap, causing severe burns and injuries."
        },
        Action {
          caption: "Forcefully smash open the chest",
          attribute_check: vec![
            STR
          ],
          success: "Chest easily breaks apart, revealing intact potions and gold.",
          partial_success: "Chest breaks, contents partly destroyed, shards injuring you slightly.",
          failure: "Chest violently explodes upon impact, badly injuring you."
        },
        Action {
          caption: "Carry chest back to town for inspection",
          attribute_check: vec![
            STR,
            STA
          ],
          success: "You heroically carry chest back, impressing villagers and receiving generous rewards.",
          partial_success: "You manage to return, though exhausting yourself greatly but still gaining moderate rewards.",
          failure: "You collapse midway from exhaustion, injuring yourself and destroying the loot."
        },
        Action {
          caption: "Leave mysterious chest behind",
          attribute_check: vec![],
          success: "Choosing caution over greed, you leave the chest untouched and safe from harm.",
          partial_success: "",
          failure: ""
        }
      ]
    },
    Event {
      caption: "The Lost Banner of Moruvia",
      description: "The town’s cherished battle banner hangs disgracefully on a tree, abandoned in retreat by the Dark Knights.",
      actions: vec![
        Action {
          caption: "Climb up gracefully to retrieve the banner",
          attribute_check: vec![
            AGL,
            LCK
          ],
          success: "You elegantly retrieve the banner, earning town-wide praises!",
          partial_success: "You successfully get the banner but fall clumsily, sustaining minor scratches.",
          failure: "You slip badly, crashing painfully into sharp branches below."
        },
        Action {
          caption: "Chop the tree down to claim the banner",
          attribute_check: vec![
            STR
          ],
          success: "Banner claimed quickly, with minimal effort!",
          partial_success: "You retrieve the banner, but falling branches hit you, causing injuries.",
          failure: "The tree falls unpredictably, seriously injuring you."
        },
        Action {
          caption: "Shoot it down carefully",
          attribute_check: vec![
            AGL,
            INT
          ],
          success: "Remarkably accurate shot retrieves banner flawlessly without damage.",
          partial_success: "The banner comes down slightly damaged but intact enough for pride.",
          failure: "You accidentally tear the banner completely, angering the townsfolk."
        },
        Action {
          caption: "Decide it’s not worth the risk",
          attribute_check: vec![],
          success: "Ignoring communal banners, you focus on your health and move forward cautiously.",
          partial_success: "",
          failure: ""
        }
      ]
    },
    Event {
      caption: "Trapped Dark Knight",
      description: "A Dark Knight lays injured and trapped under heavy debris, muttering dramatic speeches about fate.",
      actions: vec![
        Action {
          caption: "Rescue the knight honorably",
          attribute_check: vec![
            STR,
            STA
          ],
          success: "Rescued, the humbled knight hands you rare treasures with gratitude.",
          partial_success: "You free him but strain yourself badly—he offers minor rewards with grudging respect.",
          failure: "Your failed attempt worsens both his and your injuries."
        },
        Action {
          caption: "Interrogate the knight before freeing him",
          attribute_check: vec![
            INT
          ],
          success: "He reluctantly shares valuable secrets before you free him safely.",
          partial_success: "His rambling provides small hints, though you injure yourself freeing him clumsily.",
          failure: "Insults from your interrogation lead nowhere, and your failed rescue worsens his predicament."
        },
        Action {
          caption: "Leave the knight to his monologues",
          attribute_check: vec![],
          success: "You leave him reciting about destiny, ignoring the opportunity.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Take his belongings without helping",
          attribute_check: vec![
            LCK
          ],
          success: "Amid his drama, you smoothly retrieve valuables unnoticed.",
          partial_success: "You manage small loots but he curses loudly, alerting lurking wildlife causing you minor injuries.",
          failure: "He spots your attempt, babbling loudly and alerting hidden goblin stragglers who ambush you."
        }
      ]
    },
    Event {
      caption: "Goblin Explosive Trap",
      description: "You stumble upon poorly concealed goblin explosives rigged carelessly beneath abandoned gear.",
      actions: vec![
        Action {
          caption: "Safely dismantle explosives",
          attribute_check: vec![
            INT,
            AGL
          ],
          success: "Defused expertly, explosives become useful tools safely.",
          partial_success: "Minor explosion triggers during dismantling, causing small injuries but securing valuable materials.",
          failure: "Explosives detonate spectacularly, badly injuring you."
        },
        Action {
          caption: "Destroy explosives from distance",
          attribute_check: vec![
            AGL
          ],
          success: "Explosion safely contained. Path clear without injuries.",
          partial_success: "A loud blast causes small injuries and alerts local beasts to your presence.",
          failure: "Explosion triggers unintended secondary blasts, causing major injury."
        },
        Action {
          caption: "Ignore dangerous explosives",
          attribute_check: vec![],
          success: "You cautiously move away, leaving explosives untouched and avoiding danger.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Try to take explosives for later",
          attribute_check: vec![
            LCK
          ],
          success: "Luck favors you, granting you functional explosive devices for future use.",
          partial_success: "You salvage some explosives, others explode causing minor injuries.",
          failure: "Explosives immediately ignite causing a devastating blast."
        }
      ]
    },
    Event {
      caption: "Abandoned Battle Plans",
      description: "On a discarded table lie detailed attack plans revealing enemy strategies and potential hidden assets nearby.",
      actions: vec![
        Action {
          caption: "Closely analyze the plans",
          attribute_check: vec![
            INT
          ],
          success: "You discover the location of valuable hidden resources!",
          partial_success: "You gain partial insights but paper cuts also sting annoyingly.",
          failure: "You misinterpret badly drawn maps leading to false clues and wasted efforts."
        },
        Action {
          caption: "Bring the plans back for rewards",
          attribute_check: vec![
            STA
          ],
          success: "Villagers reward you handsomely for valuable intelligence.",
          partial_success: "You eventually deliver plans but exhaust yourself tremendously.",
          failure: "You lose plans en-route, suffering shame and fatigue."
        },
        Action {
          caption: "Destroy the vile plans",
          attribute_check: vec![],
          success: "You confidently burn the vile tactics, ensuring no enemy reuse.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Ignore boring paperwork completely",
          attribute_check: vec![],
          success: "You find strategic plans tedious and decide you have better things to do.",
          partial_success: "",
          failure: ""
        }
      ]
    }
  ]
}
}