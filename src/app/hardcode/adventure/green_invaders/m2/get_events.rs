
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
      caption: "Orc Chief's Personal Chest",
      description: "After ensuring the Orc Chief is defeated, you spot an intricately decorated chest in his quarters. It probably holds valuables or traps...",
      actions: vec![
        Action {
          caption: "Open it carefully and quietly",
          attribute_check: vec![
            AGL,
            LCK
          ],
          success: "You skillfully disarm the trap and find rare treasures inside!",
          partial_success: "You trigger a minor trap, causing small injury but still recovering loot.",
          failure: "The trap explodes violently causing severe injury. The chest is destroyed."
        },
        Action {
          caption: "Bash open the chest forcefully",
          attribute_check: vec![
            STR
          ],
          success: "Your brute force shatters the chest harmlessly, revealing its valuable contents.",
          partial_success: "Your powerful blow damages valuable items within. You sustain slight injury from splinters.",
          failure: "The chest violently bursts, severely injuring you and scattering worthless remains."
        },
        Action {
          caption: "Analyze chest carefully for magical traps",
          attribute_check: vec![
            INT
          ],
          success: "You identify and safely neutralize magical protections, gaining magical artifacts.",
          partial_success: "You partly neutralize magic but it still hurts you slightly, items damaged.",
          failure: "Magical trap backfires badly causing significant injuries."
        },
        Action {
          caption: "Ignore chest and move on",
          attribute_check: vec![],
          success: "You wisely avoid potential hazards and walk away unharmed.",
          partial_success: "",
          failure: ""
        }
      ]
    },
    Event {
      caption: "Captured Tavern Owner",
      description: "A weakened voice calls for help from a dimly-lit cage where an Orc prisoner lies trapped.",
      actions: vec![
        Action {
          caption: "Quickly pick the cage lock",
          attribute_check: vec![
            AGL,
            INT
          ],
          success: "You skillfully release the tavern owner; they thankfully offer useful supplies.",
          partial_success: "You stumble slightly hurting yourself, but owner is freed and shares minor rewards.",
          failure: "You fail badly, hurting both yourself and the prisoner, who angrily departs when freed."
        },
        Action {
          caption: "Pry open cage bars physically",
          attribute_check: vec![
            STR
          ],
          success: "You easily break bars and rescue grateful survivor who rewards you handsomely.",
          partial_success: "Your brute strength frees him but you strain yourself slightly.",
          failure: "Bars snap violently, injuring you and annoying prisoner who leaves without reward."
        },
        Action {
          caption: "Carry cage intact to nearest town",
          attribute_check: vec![
            STR,
            STA
          ],
          success: "Displaying heroic strength, you carry cage home. Your valor is praised.",
          partial_success: "You barely manage but still gain villagers' thanks though slightly injured.",
          failure: "You trip, shattering cage. Survivor unharmed but angry; you injure yourself badly."
        },
        Action {
          caption: "Leave prisoner behind",
          attribute_check: vec![],
          success: "Morally unclear but strategically safer, you proceed without distractions.",
          partial_success: "",
          failure: ""
        }
      ]
    },
    Event {
      caption: "Orcish Warbanner",
      description: "A blood-stained orcish warbanner lies abandoned. It might hold value or be dangerous...",
      actions: vec![
        Action {
          caption: "Inspect banner closely",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: "Careful examination reveals magic enhancing your strength temporarily.",
          partial_success: "You learn orc battle plans from symbols but prick your finger slightly.",
          failure: "Banner cursed! You feel drained and sickly."
        },
        Action {
          caption: "Destroy banner immediately",
          attribute_check: vec![
            STR
          ],
          success: "Destroying their banner raises morale significantly.",
          partial_success: "Banner destroyed, slight backlash hurts you mildly.",
          failure: "Dark enchantment sparks, causing serious injury."
        },
        Action {
          caption: "Ignore the cursed-looking banner",
          attribute_check: vec![],
          success: "You prudently avoid interacting with objects of dubious magic.",
          partial_success: "",
          failure: ""
        },
        Action {
          caption: "Claim the banner as a trophy",
          attribute_check: vec![
            STA,
            LCK
          ],
          success: "Taking the banner bolsters team spirit remarkably!",
          partial_success: "You take banner, raising morale slightly—though experiencing some mild unease.",
          failure: "The banner's dark aura weakens your spirit badly."
        }
      ]
    },
    Event {
      caption: "Abandoned Ale Keg",
      description: "Apparently the tavern owners did fight back—an intact keg of ale remains among the battleground!",
      actions: vec![
        Action {
          caption: "Drink from the keg cheerfully",
          attribute_check: vec![
            STA,
            LCK
          ],
          success: "Ale invigorates you! Restoring health and stamina.",
          partial_success: "OLD ale, makes you dizzy but oddly invigorated slightly.",
          failure: "Spoiled ale! You feel terribly sick and sluggish."
        },
        Action {
          caption: "Take keg back to townsfolk",
          attribute_check: vec![
            STR,
            STA
          ],
          success: "Returning ale to grateful townsfolk earns you joyous festivities and rewards.",
          partial_success: "Exhausted by weight, you deliver half-empty keg earning slight praise.",
          failure: "You spill ale en route, angering locals and hurting yourself."
        },
        Action {
          caption: "Check ale carefully first",
          attribute_check: vec![
            INT
          ],
          success: "Confirming safety of ale, you partake carefully recovering energy.",
          partial_success: "Partial inspection, slightly beneficial but you waste valuable time.",
          failure: "Misjudged horribly; foul ale sickens you."
        },
        Action {
          caption: "Move on without ale",
          attribute_check: vec![],
          success: "You refuse to risk intoxication or poisoning and stroll away clearheaded.",
          partial_success: "",
          failure: ""
        }
      ]
    },
    Event {
      caption: "Ambush from Hiding Survivor",
      description: "A frightened survivor hiding amongst debris mistakes you for another group of marauding Orcs and prepares to attack.",
      actions: vec![
        Action {
          caption: "Calmly speak to reassure survivor",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: "Your calming voice convinces them, earning their thanks and helpful supplies.",
          partial_success: "Survivor calms slightly, still wary but provides minor assistance.",
          failure: "Your voice irritates them further; they attack, causing injury before fleeing."
        },
        Action {
          caption: "Quick reflexes to dodge preliminary attacks",
          attribute_check: vec![
            AGL
          ],
          success: "Nimbly dodging attacks impresses survivor. They apologize and reward you.",
          partial_success: "Partially dodged, minimal injury but survivor apologizes.",
          failure: "You get struck painfully, survivor flees scared."
        },
        Action {
          caption: "Restrain the survivor calmly",
          attribute_check: vec![
            STR,
            AGL
          ],
          success: "Safely restrained, survivor calms down and rewards your strength and kindness.",
          partial_success: "Slightly hurt yourself in struggle, survivor reluctantly calm.",
          failure: "Survivor injures you seriously then escapes."
        },
        Action {
          caption: "Quickly leave survivor alone",
          attribute_check: vec![],
          success: "Choosing safety, you distance yourself efficiently.",
          partial_success: "",
          failure: ""
        }
      ]
    }
  ]
}
}