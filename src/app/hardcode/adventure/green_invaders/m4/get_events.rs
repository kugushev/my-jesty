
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
      caption: "Hidden Armory Unveiled",
      description: "After defeating the Dark Knights, a secret passage opens, revealing an armory filled with gleaming weapons and armor.",
      actions: vec![
        Action {
          caption: "Carefully investigate the weapons",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: ActionResult {
            label: "You identify expertly-crafted weapons hidden among the common stock.",
            consequences: vec![
              BonusToAllSTR,
              BonusToAllAGL
            ]
          },
          partial_success: ActionResult {
            label: "You pick decent weapons, but overlook hidden traps in the rack.",
            consequences: vec![
              BonusToAllSTR,
              SmallDamageToHero
            ]
          },
          failure: ActionResult {
            label: "A hidden trap triggers, wounding you seriously.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Forcefully dismantle the armory storage",
          attribute_check: vec![
            STR
          ],
          success: ActionResult {
            label: "Your mighty blow reveals valuable potions and healing items.",
            consequences: vec![
              OnePotionToAll,
              HealAll
            ]
          },
          partial_success: ActionResult {
            label: "The racks collapse, granting limited access but some items break.",
            consequences: vec![
              CoupleOfPotionsToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult {
            label: "The storage collapses violently on you, causing injury.",
            consequences: vec![
              CriticalDamageToHero
            ]
          }
        },
        Action {
          caption: "Search quickly for medical supplies",
          attribute_check: vec![
            AGL
          ],
          success: ActionResult {
            label: "You swiftly locate and retrieve healing potions.",
            consequences: vec![
              CoupleOfPotionsToHero
            ]
          },
          partial_success: ActionResult {
            label: "You find a potion, but cause a shelf to fall on yourself.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult {
            label: "In your haste, you trip severely injuring yourself.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Ignore the armory, it's probably another trap",
          attribute_check: vec![],
          success: ActionResult {
            label: "Deciding caution is prudent, you simply move along safely.",
            consequences: vec![]
          },
          partial_success: ActionResult::none(),
          failure: ActionResult::none()
        }
      ]
    },
    Event {
      caption: "A Whisper from the Shadows",
      description: "As the last knight falls, you hear movement; someone is hiding nearby.",
      actions: vec![
        Action {
          caption: "Call them out openly",
          attribute_check: vec![
            STA
          ],
          success: ActionResult {
            label: "A frightened peasant emerges gratefully, offering healing herbs.",
            consequences: vec![
              HealHero,
              OnePotionToHero
            ]
          },
          partial_success: ActionResult {
            label: "A peasant alerts you about remaining traps, but panics and hurts you slightly in confusion.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult {
            label: "Your loud approach scares the hiding peasant who flees, triggering a nearby trap.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Sneak in quietly to investigate",
          attribute_check: vec![
            AGL
          ],
          success: ActionResult {
            label: "You silently reach a grateful survivor holding extra potions.",
            consequences: vec![
              CoupleOfPotionsToHero
            ]
          },
          partial_success: ActionResult {
            label: "You startle the peasant, gaining one item but tripping in the dark.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult {
            label: "You make noise, frightening the survivor away without reward.",
            consequences: vec![
              SmallDamageToHero
            ]
          }
        },
        Action {
          caption: "Ignore noise, proceed cautiously",
          attribute_check: vec![],
          success: ActionResult {
            label: "Avoiding unnecessary risks, you safely regroup with your companions.",
            consequences: vec![]
          },
          partial_success: ActionResult::none(),
          failure: ActionResult::none()
        },
        Action {
          caption: "Intimidate the hidden figure to surrender",
          attribute_check: vec![
            STR,
            LCK
          ],
          success: ActionResult {
            label: "The hidden enemy surrenders immediately, providing useful intel.",
            consequences: vec![
              LvlUpHero
            ]
          },
          partial_success: ActionResult {
            label: "Enemy hesitates before fleeing; you glean minimal info while straining your voice.",
            consequences: vec![
              SmallDamageToHero,
              BonusToHeroINT
            ]
          },
          failure: ActionResult {
            label: "The figure ambushes and escapes, harming you in process.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        }
      ]
    },
    Event {
      caption: "Lost Horses Stables",
      description: "You've found the knights' horses left behind, restless but healthy.",
      actions: vec![
        Action {
          caption: "Calm and examine the horses carefully",
          attribute_check: vec![
            AGL,
            INT
          ],
          success: ActionResult {
            label: "Your gentle method successfully calms the horses, increasing your agility and stamina.",
            consequences: vec![
              BonusToAllAGL,
              BonusToAllSTA
            ]
          },
          partial_success: ActionResult {
            label: "You calm most horses but one kicks out, bruising you.",
            consequences: vec![
              BonusToHeroAGL,
              SmallDamageToHero
            ]
          },
          failure: ActionResult {
            label: "The horses panic and trample, injuring you badly.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Leave horses alone",
          attribute_check: vec![],
          success: ActionResult {
            label: "Deciding they're unnecessary trouble, you leave the animals alone.",
            consequences: vec![]
          },
          partial_success: ActionResult::none(),
          failure: ActionResult::none()
        }
      ]
    },
    Event {
      caption: "Suspicious Campfire",
      description: "An abandoned campfire smolders suspiciously close by.",
      actions: vec![
        Action {
          caption: "Investigate swiftly",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: ActionResult {
            label: "You discover hidden supplies behind the fire pit.",
            consequences: vec![
              OnePotionToAll,
              LvlUpHero
            ]
          },
          partial_success: ActionResult {
            label: "You grab some supplies, but the dying fire burns you slightly.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult {
            label: "The lingering embers badly burn your hand.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Extinguish fire and ignore everything else",
          attribute_check: vec![],
          success: ActionResult {
            label: "You extinguish it safely, proceeding without incident.",
            consequences: vec![]
          },
          partial_success: ActionResult::none(),
          failure: ActionResult::none()
        }
      ]
    },
    Event {
      caption: "Remaining Knight's Journal",
      description: "You discover a knight's discarded journal that might contain vital clues.",
      actions: vec![
        Action {
          caption: "Carefully read and decipher the journal",
          attribute_check: vec![
            INT
          ],
          success: ActionResult {
            label: "The journal provides important intel, granting you strategic insights.",
            consequences: vec![
              LvlUpAll
            ]
          },
          partial_success: ActionResult {
            label: "Partial insight is gained but deciphering it causes headaches.",
            consequences: vec![
              BonusToHeroINT,
              SmallDamageToHero
            ]
          },
          failure: ActionResult {
            label: "Confusing passages lead to frustration, negatively affecting your morale.",
            consequences: vec![
              TraumaToHeroINT
            ]
          }
        }
      ]
    },
    Event {
      caption: "Begging Peasant Survivor",
      description: "A wounded peasant emerges from hiding, begging for mercy and offering a hidden stash as thanks.",
      actions: vec![
        Action {
          caption: "Treat their wounds and accept reward",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: ActionResult {
            label: "You efficiently treat the peasant’s wounds. Grateful, he gives you potions he's hidden.",
            consequences: vec![
              HealAll,
              CoupleOfPotionsToHero
            ]
          },
          partial_success: ActionResult {
            label: "You manage basic treatment; he hands you one potion as thanks before fainting.",
            consequences: vec![
              HealHero,
              OnePotionToHero
            ]
          },
          failure: ActionResult {
            label: "You worsen his wounds accidentally, losing the reward and feeling shameful.",
            consequences: vec![
              TraumaToHeroINT
            ]
          }
        },
        Action {
          caption: "Take reward by force",
          attribute_check: vec![
            STR
          ],
          success: ActionResult {
            label: "Fearful, the peasant quickly hands all his potions.",
            consequences: vec![
              CoupleOfPotionsToHero
            ]
          },
          partial_success: ActionResult {
            label: "You get one potion, but the shock injures the peasant further, haunting your conscience.",
            consequences: vec![
              OnePotionToHero,
              TraumaToHeroLCK
            ]
          },
          failure: ActionResult {
            label: "The peasant flees and tells others of your cruelty, shaming you deeply.",
            consequences: vec![
              TraumaToHeroLCK
            ]
          }
        },
        Action {
          caption: "Ignore the peasant",
          attribute_check: vec![],
          success: ActionResult {
            label: "You decide not to waste your time with the desperate peasant.",
            consequences: vec![]
          },
          partial_success: ActionResult::none(),
          failure: ActionResult::none()
        },
        Action {
          caption: "Sneakily follow him to his stash",
          attribute_check: vec![
            AGL
          ],
          success: ActionResult {
            label: "You stealthily track and locate the hidden stash, obtaining valuable potions.",
            consequences: vec![
              CoupleOfPotionsToHero,
              BonusToHeroAGL
            ]
          },
          partial_success: ActionResult {
            label: "You successfully find the stash but twist an ankle in the process.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult {
            label: "You loudly trip and alert other angry survivors to your location.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        }
      ]
    },
    Event {
      caption: "Dark Knights' Abandoned Camp",
      description: "You've discovered the hastily abandoned camp of the Dark Knights, crates and gear scattered everywhere.",
      actions: vec![
        Action {
          caption: "Carefully search for valuables",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: ActionResult {
            label: "Your thorough search yields quality armor and potions.",
            consequences: vec![
              OnePotionToAll,
              BonusToAllSTA
            ]
          },
          partial_success: ActionResult {
            label: "You find useful gear but injure yourself lifting heavy objects.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult {
            label: "You trigger an unnoticed trap, taking damage.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Quickly grab random items",
          attribute_check: vec![
            AGL,
            LCK
          ],
          success: ActionResult {
            label: "Fast action rewards you with surprise potions!",
            consequences: vec![
              CoupleOfPotionsToHero
            ]
          },
          partial_success: ActionResult {
            label: "You snatch a single potion but trigger a damaging spike trap!",
            consequences: vec![
              OnePotionToHero,
              MediumDamageToHero
            ]
          },
          failure: ActionResult {
            label: "Rushing blindly, you injure yourself badly on scattered weapons.",
            consequences: vec![
              CriticalDamageToHero
            ]
          }
        },
        Action {
          caption: "Burn the camp to send a message",
          attribute_check: vec![
            STR
          ],
          success: ActionResult {
            label: "Your intimidation pays off, granting your squad confidence.",
            consequences: vec![
              BonusToAllSTR
            ]
          },
          partial_success: ActionResult {
            label: "The fire spreads rapidly, slightly burning you in the chaos.",
            consequences: vec![
              BonusToHeroSTR,
              MediumDamageToHero
            ]
          },
          failure: ActionResult {
            label: "A sudden explosion knocks you back, leaving you injured.",
            consequences: vec![
              CriticalDamageToHero
            ]
          }
        },
        Action {
          caption: "Ignore the camp completely",
          attribute_check: vec![],
          success: ActionResult {
            label: "Deciding not to waste time, you move on.",
            consequences: vec![]
          },
          partial_success: ActionResult::none(),
          failure: ActionResult::none()
        }
      ]
    },
    Event {
      caption: "Hidden Ambush Survivor",
      description: "A Dark Knight pretending death leaps at your group unexpectedly!",
      actions: vec![
        Action {
          caption: "Quick reflexes to dodge",
          attribute_check: vec![
            AGL
          ],
          success: ActionResult {
            label: "You skillfully evade, knocking the attacker unconscious and looting him.",
            consequences: vec![
              BonusToHeroAGL,
              OnePotionToHero
            ]
          },
          partial_success: ActionResult {
            label: "You dodge but receive a minor cut.",
            consequences: vec![
              SmallDamageToHero
            ]
          },
          failure: ActionResult {
            label: "You're heavily wounded by the surprise strike!",
            consequences: vec![
              CriticalDamageToHero
            ]
          }
        },
        Action {
          caption: "Overpower the attacker immediately",
          attribute_check: vec![
            STR,
            STA
          ],
          success: ActionResult {
            label: "You effortlessly subdue the attacker, feeling powerful.",
            consequences: vec![
              BonusToHeroSTR,
              HealHero
            ]
          },
          partial_success: ActionResult {
            label: "The attacker struggles fiercely; you manage but strain yourself.",
            consequences: vec![
              BonusToHeroSTR,
              MediumDamageToHero
            ]
          },
          failure: ActionResult {
            label: "He manages a powerful strike, severely injuring you.",
            consequences: vec![
              CriticalDamageToHero
            ]
          }
        },
        Action {
          caption: "Try reasoning with attacker",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: ActionResult {
            label: "Surprised by your logic, he surrenders and gifts you potions for mercy.",
            consequences: vec![
              OnePotionToHero,
              BonusToHeroINT
            ]
          },
          partial_success: ActionResult {
            label: "The knight hesitates, giving your teammates chance to disarm him favorably—but you sustain a minor injury.",
            consequences: vec![
              SmallDamageToHero,
              BonusToHeroINT
            ]
          },
          failure: ActionResult {
            label: "Your attempt at reasoning only enrages him further.",
            consequences: vec![
              CriticalDamageToHero
            ]
          }
        },
        Action {
          caption: "Escape to safety",
          attribute_check: vec![],
          success: ActionResult {
            label: "Avoiding confrontation, you safely retreat.",
            consequences: vec![]
          },
          partial_success: ActionResult::none(),
          failure: ActionResult::none()
        }
      ]
    }
  ]
}
}