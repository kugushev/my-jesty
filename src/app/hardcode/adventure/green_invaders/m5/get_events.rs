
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
      caption: "Loot Wagon Discovered",
      description: "A goblin wagon piled high with goods stands abandoned amid the chaos. It seems hastily left.",
      actions: vec![
        Action {
          caption: "Carefully check for traps",
          attribute_check: vec![
            INT,
            AGL
          ],
          success: ActionResult::Result {
            label: "You deftly disable a hidden goblin bomb, safely retrieving valuable supplies.",
            consequences: vec![
              CoupleOfPotionsToHero,
              BonusToHeroINT
            ]
          },
          partial_success: ActionResult::Result {
            label: "You trigger a trap but manage to dodge most damage while grabbing a potion.",
            consequences: vec![
              SmallDamageToHero,
              OnePotionToHero
            ]
          },
          failure: ActionResult::Result {
            label: "A cleverly hidden trap detonates, injuring you and destroying contents.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Quickly loot without checking",
          attribute_check: vec![
            LCK
          ],
          success: ActionResult::Result {
            label: "Fortune favors you—the loot comes free easily and safely.",
            consequences: vec![
              OnePotionToAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "You grab loot but trigger a minor trap, taking damage.",
            consequences: vec![
              SmallDamageToHero,
              OnePotionToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Your luck betrays you; you activate a hidden trap suffering painful injuries.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Ignore suspicious wagon",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "Better safe than sorry; you move ahead cautiously.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Destroy Wagon from afar",
          attribute_check: vec![
            STR
          ],
          success: ActionResult::Result {
            label: "Your powerful strike detonates explosives safely from a distance.",
            consequences: vec![
              BonusToHeroSTR
            ]
          },
          partial_success: ActionResult::Result {
            label: "Explosive debris slightly injures your group but confirms wagon was dangerous.",
            consequences: vec![
              SmallDamageToAll,
              BonusToHeroSTR
            ]
          },
          failure: ActionResult::Result {
            label: "Misjudging the distance, you detonate the wagon close enough to harm everyone.",
            consequences: vec![
              MediumDamageToAll
            ]
          }
        }
      ]
    },
    Event {
      caption: "Surviving Villagers",
      description: "You discover villagers hiding beneath makeshift cover, terrified but alive.",
      actions: vec![
        Action {
          caption: "Assist villagers medically",
          attribute_check: vec![
            INT,
            STA
          ],
          success: ActionResult::Result {
            label: "Your timely intervention aids villagers; grateful, they reward you with rare herbs.",
            consequences: vec![
              HealAll,
              LvlUpHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You save many but strain yourself severely in the process.",
            consequences: vec![
              MediumDamageToHero,
              OnePotionToAll
            ]
          },
          failure: ActionResult::Result {
            label: "Your clumsy assistance worsens the situation, humiliating your party.",
            consequences: vec![
              TraumaToAllINT
            ]
          }
        },
        Action {
          caption: "Escort villagers safely out",
          attribute_check: vec![
            AGL,
            LCK
          ],
          success: ActionResult::Result {
            label: "You swiftly guide villagers to safety and feel inspired by their gratitude.",
            consequences: vec![
              BonusToAllAGL
            ]
          },
          partial_success: ActionResult::Result {
            label: "Some villagers lag behind; helping them slightly injures your group.",
            consequences: vec![
              SmallDamageToAll,
              BonusToHeroAGL
            ]
          },
          failure: ActionResult::Result {
            label: "Ambushed during escort; villagers scatter and your team is injured.",
            consequences: vec![
              MediumDamageToAll
            ]
          }
        },
        Action {
          caption: "Tell villagers to stay hidden",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You advise them to stay hidden, allowing you to proceed unhindered.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Demand reward first",
          attribute_check: vec![
            LCK
          ],
          success: ActionResult::Result {
            label: "Ashamed yet agreeing, villagers grant you supplies in advance.",
            consequences: vec![
              OnePotionToAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "Villagers don't have much; your insensitive demands demoralize your group.",
            consequences: vec![
              TraumaToAllLCK
            ]
          },
          failure: ActionResult::Result {
            label: "Angered by your selfishness, villagers refuse to cooperate further.",
            consequences: vec![
              TraumaToHeroLCK
            ]
          }
        }
      ]
    },
    Event {
      caption: "Hidden Orc Champion",
      description: "A concealed Orc champion emerges, challenging you in desperation.",
      actions: vec![
        Action {
          caption: "Duel honorably",
          attribute_check: vec![
            STR,
            STA
          ],
          success: ActionResult::Result {
            label: "You defeat the champion in honorable combat, boosting your esteem.",
            consequences: vec![
              LvlUpHero,
              BonusToHeroSTR
            ]
          },
          partial_success: ActionResult::Result {
            label: "You win narrowly, exhausted and slightly wounded.",
            consequences: vec![
              SmallDamageToHero,
              BonusToHeroSTR
            ]
          },
          failure: ActionResult::Result {
            label: "The champion defeats and humiliates you briefly.",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroSTA
            ]
          }
        },
        Action {
          caption: "All attack at once",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You swiftly eliminate the threat efficiently, ensuring team safety.",
            consequences: vec![
              BonusToAllSTR
            ]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Treacherous Ground",
      description: "The aftermath reveals hidden pits and traps set by retreating goblins.",
      actions: vec![
        Action {
          caption: "Scout ahead cautiously",
          attribute_check: vec![
            INT,
            AGL
          ],
          success: ActionResult::Result {
            label: "Careful scouting saves your team from hidden dangers.",
            consequences: vec![
              BonusToHeroAGL,
              BonusToHeroINT
            ]
          },
          partial_success: ActionResult::Result {
            label: "You spot most dangers, but aren't fast enough to avoid all harm.",
            consequences: vec![
              SmallDamageToHero,
              BonusToHeroINT
            ]
          },
          failure: ActionResult::Result {
            label: "Failing to recognize traps, you injure yourself badly.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        }
      ]
    },
    Event {
      caption: "Victory Banquet Awaits",
      description: "A messenger announces a celebration banquet in your honor, promising recovery and rest.",
      actions: vec![
        Action {
          caption: "Attend the banquet",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "The feast rejuvenates your spirits completely.",
            consequences: vec![
              HealAll,
              LvlUpAll
            ]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Goblin Treasure Stash",
      description: "With the enemy forces routed, a camouflaged chest gleams mysteriously behind fallen goblin standards.",
      actions: vec![
        Action {
          caption: "Carefully unlock the chest",
          attribute_check: vec![
            INT,
            AGL
          ],
          success: ActionResult::Result {
            label: "Your precise skill pays off, revealing potent potions within!",
            consequences: vec![
              OnePotionToAll,
              LvlUpHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You partially open it, retrieving some loot but cutting yourself on sharp edges.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Triggering an alarm mechanism, spikes slash your arm!",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Smash the chest open",
          attribute_check: vec![
            STR
          ],
          success: ActionResult::Result {
            label: "Chest breaks easily, revealing hidden healing potions!",
            consequences: vec![
              CoupleOfPotionsToHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You smash it roughly, damaging some loot but securing some potions.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "The chest bursts violently, leaving shrapnel injuries.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Inspect chest surroundings",
          attribute_check: vec![
            LCK
          ],
          success: ActionResult::Result {
            label: "You spot a hidden compartment nearby with even better loot!",
            consequences: vec![
              BonusToHeroLCK,
              OnePotionToAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "You find a small vial but step on a concealed spike trap.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "You found nothing but suffered misfortune wandering about.",
            consequences: vec![
              SmallDamageToHero
            ]
          }
        },
        Action {
          caption: "Ignore the suspicious chest",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You decide caution is best and proceed ahead unscathed.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Surviving Orc Warrior",
      description: "You hear a quiet groan: one surviving Orc warrior remains, grievously wounded.",
      actions: vec![
        Action {
          caption: "Help the wounded Orc",
          attribute_check: vec![
            STA,
            INT
          ],
          success: ActionResult::Result {
            label: "Grateful Orc shares secret training techniques of his clan!",
            consequences: vec![
              BonusToAllSTR,
              HealHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "Orc thanks you briefly but draws a last breath, giving you insight with sorrow.",
            consequences: vec![
              LvlUpHero,
              TraumaToHeroINT
            ]
          },
          failure: ActionResult::Result {
            label: "Orc lashes out in fear, injuring you severely before perishing.",
            consequences: vec![
              CriticalDamageToHero
            ]
          }
        },
        Action {
          caption: "Interrogate the Orc aggressively",
          attribute_check: vec![
            STR,
            LCK
          ],
          success: ActionResult::Result {
            label: "Orc reveals a hidden stash of potions to you.",
            consequences: vec![
              CoupleOfPotionsToHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "Orc gives vague clues but manages one dying punch.",
            consequences: vec![
              OnePotionToHero,
              MediumDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "The Orc reveals nothing and wounds you in his last defiant strike.",
            consequences: vec![
              CriticalDamageToHero
            ]
          }
        },
        Action {
          caption: "End his suffering swiftly",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You give mercy swiftly and respectfully, feeling honorable.",
            consequences: vec![
              BonusToHeroSTA
            ]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Leave him to his fate",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You leave without further incident, preserving your strength.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Hidden Dark Knight Documents",
      description: "Scattered on the ground, you notice detailed battle plans left by Dark Knights.",
      actions: vec![
        Action {
          caption: "Carefully study the documents",
          attribute_check: vec![
            INT
          ],
          success: ActionResult::Result {
            label: "You glean strategic insights boosting everyone's intellect!",
            consequences: vec![
              BonusToAllINT,
              LvlUpAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "You partially understand the plans, gaining limited insights but mental stress.",
            consequences: vec![
              BonusToHeroINT,
              TraumaToHeroSTA
            ]
          },
          failure: ActionResult::Result {
            label: "Misreading the confusing notes causes severe headache and stress!",
            consequences: vec![
              TraumaToHeroINT,
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Destroy suspicious papers immediately",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You burn potential dark traps to ashes, reassuring yourself.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Sell these plans to Moruvian commanders",
          attribute_check: vec![
            LCK
          ],
          success: ActionResult::Result {
            label: "Commanders pay well, strengthening your spirits!",
            consequences: vec![
              LvlUpHero,
              OnePotionToHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "They pay a modest reward but reprimand for risking intelligence leaks.",
            consequences: vec![
              OnePotionToHero,
              TraumaToHeroLCK
            ]
          },
          failure: ActionResult::Result {
            label: "Commanders accuse you of treachery, resulting in punishment!",
            consequences: vec![
              MediumDamageToAll
            ]
          }
        },
        Action {
          caption: "Ignore the plans",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You calmly disregard the potential threat, deciding to leave well alone.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Abandoned War Standard",
      description: "The enemy's grand battle standard lies trampled and defeated, radiating symbolic strength.",
      actions: vec![
        Action {
          caption: "Claim the standard as a trophy",
          attribute_check: vec![
            STA,
            STR
          ],
          success: ActionResult::Result {
            label: "A surge of pride invigorates your entire group!",
            consequences: vec![
              BonusToAllSTA
            ]
          },
          partial_success: ActionResult::Result {
            label: "You raise it proudly but strain yourself slightly in the effort.",
            consequences: vec![
              BonusToHeroSTA,
              TraumaToHeroSTR
            ]
          },
          failure: ActionResult::Result {
            label: "The standard was heavier than anticipated, injuring your back badly.",
            consequences: vec![
              CriticalDamageToHero
            ]
          }
        },
        Action {
          caption: "Respectfully burn the standard",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You honorably eliminate a symbol of oppression, reaffirming resolve.",
            consequences: vec![
              HealAll
            ]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Walk away quietly",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "Ignoring it prevents possible unwanted attention.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Desecrate the standard openly",
          attribute_check: vec![
            LCK
          ],
          success: ActionResult::Result {
            label: "The dramatic action boosts morale significantly!",
            consequences: vec![
              BonusToHeroLCK,
              LvlUpHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "Morale is boosted slightly, but weapon shrapnel injures you.",
            consequences: vec![
              SmallDamageToHero,
              LvlUpHero
            ]
          },
          failure: ActionResult::Result {
            label: "Bad luck strikes, and you injure yourself embarrassingly.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        }
      ]
    }
  ]
}


}