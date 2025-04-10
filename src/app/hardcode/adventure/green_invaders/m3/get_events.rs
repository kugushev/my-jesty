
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
      caption: "Goblin King's Hidden Stash",
      description: "After defeating the goblin chief, you notice his throne slightly askew, suggesting something hidden behind.",
      actions: vec![
        Action {
          caption: "Move the throne gently aside",
          attribute_check: vec![
            STR,
            STA
          ],
          success: ActionResult::Result {
            label: "You smoothly move the throne aside without trouble, uncovering useful supplies.",
            consequences: vec![
              OnePotionToAll,
              HealAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "You manage to shift the heavy throne, though strain yourself in the process. Still, some treasure is found.",
            consequences: vec![
              OnePotionToHero,
              TraumaToHeroSTA
            ]
          },
          failure: ActionResult::Result {
            label: "You strain your muscles badly without any positive result.",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroSTA
            ]
          }
        },
        Action {
          caption: "Search it carefully for traps first",
          attribute_check: vec![
            INT,
            AGL
          ],
          success: ActionResult::Result {
            label: "With your sharp senses, you disarm a concealed spike trap and obtain a precious potion cache.",
            consequences: vec![
              CoupleOfPotionsToHero,
              BonusToHeroINT
            ]
          },
          partial_success: ActionResult::Result {
            label: "You find the trap but trigger it accidentally, suffering small injuries yet retrieving a potion.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "You trigger an unseen trap painfully.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Break the throne open forcefully",
          attribute_check: vec![
            STR
          ],
          success: ActionResult::Result {
            label: "You smash open the throne, showers of gold unveil hidden riches.",
            consequences: vec![
              LvlUpHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You break the throne, but splinters hurt you, while you find some items.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "You painfully injure yourself as the throne withstands your brute force.",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroSTR
            ]
          }
        },
        Action {
          caption: "Leave the throne untouched",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You wisely decide not to take risks and back away.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Captured Villagers",
      description: "Goblin prisoners huddle frightened in the corner. They need your help to return home safely.",
      actions: vec![
        Action {
          caption: "Escort villagers to safety",
          attribute_check: vec![
            STA,
            AGL
          ],
          success: ActionResult::Result {
            label: "You safely guide villagers home. They're immensely grateful, boosting your team's morale.",
            consequences: vec![
              HealAll,
              BonusToAllSTA
            ]
          },
          partial_success: ActionResult::Result {
            label: "You manage an escort, though goblin ambushers lightly wound your party.",
            consequences: vec![
              SmallDamageToAll,
              BonusToHeroSTA
            ]
          },
          failure: ActionResult::Result {
            label: "Ambushed during escort, your team is injured protecting the villagers.",
            consequences: vec![
              MediumDamageToAll
            ]
          }
        },
        Action {
          caption: "Let villagers find their own way",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You save time but are haunted by guilt briefly.",
            consequences: vec![
              TraumaToHeroLCK
            ]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Suspicious Goblin Totem",
      description: "A bizarre goblin totem radiates magical energy, standing defiantly in the clearing.",
      actions: vec![
        Action {
          caption: "Analyze and dispel its magic",
          attribute_check: vec![
            INT
          ],
          success: ActionResult::Result {
            label: "Your knowledge removes its enchantment, improving your intellect.",
            consequences: vec![
              DoubleBonusToHeroINT
            ]
          },
          partial_success: ActionResult::Result {
            label: "You partly disrupt the magic, it hurts you slightly but grants insights.",
            consequences: vec![
              BonusToHeroINT,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Powerful backlash leaves your mind momentarily dazed and hurting.",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroINT
            ]
          }
        },
        Action {
          caption: "Smash the totem to pieces",
          attribute_check: vec![
            STR
          ],
          success: ActionResult::Result {
            label: "Destroyed easily, lifting morale and strengthening your resolve.",
            consequences: vec![
              BonusToAllSTR
            ]
          },
          partial_success: ActionResult::Result {
            label: "Your brute force shatters the totem with minor mystical injury.",
            consequences: vec![
              BonusToHeroSTR,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Mystic force deflects your blow painfully.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        }
      ]
    },
    Event {
      caption: "Goblin Ambushers",
      description: "A few surviving goblins leap from hiding spots for one last attack.",
      actions: vec![
        Action {
          caption: "Swiftly counter-attack",
          attribute_check: vec![
            AGL,
            LCK
          ],
          success: ActionResult::Result {
            label: "Your swift reaction crushes the ambush entirely, enhancing agility.",
            consequences: vec![
              BonusToHeroAGL
            ]
          },
          partial_success: ActionResult::Result {
            label: "You defeat ambushers at personal risk, taking minor damage.",
            consequences: vec![
              BonusToHeroAGL,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Caught by surprise, you suffer injuries from sneak attacks.",
            consequences: vec![
              MediumDamageToAll
            ]
          }
        }
      ]
    },
    Event {
      caption: "Goblin Weapon Cache",
      description: "Hidden weapons lie scattered, indicating a tactical goblin reserve.",
      actions: vec![
        Action {
          caption: "Loot cache thoroughly",
          attribute_check: vec![
            AGL
          ],
          success: ActionResult::Result {
            label: "You safely retrieve potions from fortress stash.",
            consequences: vec![
              CoupleOfPotionsToHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You get potions, but traps cause a small injury.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "A hidden trap wounds you seriously.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Ignore the weapons",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "Safely avoid potential risks and move ahead.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Secret Goblin Tunnel",
      description: "You discover a shady tunnel probably leading to sinister plots.",
      actions: vec![
        Action {
          caption: "Collapse the tunnel entrance",
          attribute_check: vec![
            STR,
            STA
          ],
          success: ActionResult::Result {
            label: "You close the tunnel effectively, quelling goblin reinforcements.",
            consequences: vec![
              LvlUpHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "Success, but fatigue and mild injury occurs.",
            consequences: vec![
              BonusToHeroSTA,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Tunnel partially collapses on you.",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroSTA
            ]
          }
        }
      ]
    }
  ]
}
}