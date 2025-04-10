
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
      caption: "A Cowering Dark Knight",
      description: "Behind the throne, a Dark Knight hides cowardly, visibly shaken from your latest onslaught. He might hold valuable secrets.",
      actions: vec![
        Action {
          caption: "Interrogate the Dark Knight",
          attribute_check: vec![
            INT,
            STR
          ],
          success: "Your intimidating presence reveals hidden enemy plans and gains valuable intel.",
          partial_success: "You force information out of him but suffer minor wounds as he resists briefly.",
          failure: "He tricks and injures you, escaping in the confusion."
        },
        Action {
          caption: "Let him escape as a show of mercy",
          attribute_check: vec![],
          success: "The knight flees, your act may have unforeseen consequences later.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Strike him down immediately",
          attribute_check: vec![
            AGL
          ],
          success: "Your swift strike ends the knight, granting you a useful trinket from his corpse.",
          partial_success: "He counters briefly, you gain victory with minor injuries.",
          failure: "The knight hits you hard before fleeing desperately."
        },
        Action {
          caption: "Bind and imprison him for villagers to judge",
          attribute_check: vec![
            STA,
            STR
          ],
          success: "You bind him successfully and return to town, earning community approval.",
          partial_success: "He struggles fiercely; you succeed but injure yourself slightly.",
          failure: "He breaks away painfully and escapes into the shadows."
        }
      ]
    },
    Event {
      caption: "Goblins' Feast Remains",
      description: "The Goblins abandoned their unfinished feast in panic. Some suspiciously enticing dishes remain scattered about.",
      actions: vec![
        Action {
          caption: "Try tasting the mysterious food",
          attribute_check: vec![
            LCK,
            STA
          ],
          success: "Strangely delicious! It replenishes your health and spirits completely.",
          partial_success: "Suspicious taste, yet you feel mildly refreshed alongside a stomach ache.",
          failure: "Instant regret! The food was rotten, causing severe nausea and damage."
        },
        Action {
          caption: "Investigate carefully without eating",
          attribute_check: vec![
            INT
          ],
          success: "You cleverly discover concealed treasures hidden in the food pile.",
          partial_success: "You uncover minor useful items but injure your hand on sharp bones.",
          failure: "You disturb aggressive insects dwelling inside, stinging and injuring you."
        },
        Action {
          caption: "Burn the tainted remains",
          attribute_check: vec![],
          success: "You prevent harmful effects for future explorers and feel pride in your caution.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Ignore the table and continue onward",
          attribute_check: vec![],
          success: "Better safe than sorry, you keep moving.",
          partial_success: "",
          failure: ""
        }
      ]
    },
    Event {
      caption: "Sleeping Orc's Stash",
      description: "In the corner of a demolished camp lies an armored Orc fast asleep, guarding a seemingly valuable chest.",
      actions: vec![
        Action {
          caption: "Silently steal the chest",
          attribute_check: vec![
            AGL,
            LCK
          ],
          success: "Perfectly executed stealth! You retrieve rare loot without waking the brute.",
          partial_success: "You snatch the loot but accidentally wake the Orc, fleeing with minor scrapes.",
          failure: "The Orc wakes up enraged, delivering brutal punishment before reassuming guard."
        },
        Action {
          caption: "Fight the Orc boldly",
          attribute_check: vec![
            STR,
            STA
          ],
          success: "The surprise attack overwhelms him swiftly, chest now rightfully yours!",
          partial_success: "You defeat him after fierce struggle, gaining loot at the cost of injuries.",
          failure: "Your attack fails terribly; the Orc punishes you and drives you away injured."
        },
        Action {
          caption: "Try bargaining carefully with the Orc",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: "Your persuasive words earn his amused respect, and he gifts you items.",
          partial_success: "Amused yet annoyed, he offers small rewards but injures you slightly.",
          failure: "Offending his pride badly, you barely escape a devastatingly angry Orc."
        },
        Action {
          caption: "Walk away quietly, choosing greedless caution",
          attribute_check: vec![],
          success: "Sometimes discretion truly is wiser than valor.",
          partial_success: "",
          failure: ""
        }
      ]
    },
    Event {
      caption: "Ominous Banner Left Behind",
      description: "You find a menacing banner left behind, radiating darkness and unknown energies.",
      actions: vec![
        Action {
          caption: "Examine mystical banner carefully",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: "A dark enchantment yields powers to you for future fights!",
          partial_success: "You harness limited power from it but suffer mystical backlash.",
          failure: "The banner's curse severely harms and weakens you."
        },
        Action {
          caption: "Destroy it decisively",
          attribute_check: vec![
            STR
          ],
          success: "Banner destroyed safely, removing a future sinister threat.",
          partial_success: "The banner's destruction releases painful magic, hurting you slightly.",
          failure: "An explosion injures you seriously when banner destruction backfires."
        },
        Action {
          caption: "Keep banner as a trophy",
          attribute_check: vec![
            STA,
            LCK
          ],
          success: "You bravely carry it, proudly boosting allies' morale later.",
          partial_success: "You take it, but its dark aura slightly saps your stamina.",
          failure: "Its sinister curse cripples your strength immediately."
        },
        Action {
          caption: "Wisely decide to ignore the corrupted object",
          attribute_check: vec![],
          success: "You avoid any risks, leaving evil untouched and harmless for now.",
          partial_success: "",
          failure: ""
        }
      ]
    },
    Event {
      caption: "Secret Passage Uncovered",
      description: "Your battle hastily revealed an old, forgotten passageway leading into darkness.",
      actions: vec![
        Action {
          caption: "Explore passage bravely",
          attribute_check: vec![
            LCK,
            INT
          ],
          success: "You uncover hidden treasure stashed long ago, wealth now yours!",
          partial_success: "You find minor valuables in the dim corridor but are wounded by traps within.",
          failure: "Passage collapses slightly, causing grave immediate injuries."
        },
        Action {
          caption: "Seal the passage quickly",
          attribute_check: vec![
            STR
          ],
          success: "You seal any future threats easily and quickly.",
          partial_success: "You close the passage, straining yourself with small injuries.",
          failure: "You severely injure yourself trying fruitlessly to block the path."
        },
        Action {
          caption: "Mark it on a map and move along",
          attribute_check: vec![],
          success: "You wisely leave exploration to later adventurers.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Rest at entrance briefly for recovery",
          attribute_check: vec![
            STA
          ],
          success: "You find peaceful rest, greatly restoring your strength.",
          partial_success: "Your rest slightly restores you, but passage’s eerie aura leaves restless memories.",
          failure: "No rest found, unsettling noises worsening your condition."
        }
      ]
    }
  ]
}
}