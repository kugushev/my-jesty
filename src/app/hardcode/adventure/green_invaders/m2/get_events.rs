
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
      caption: "Orc Cookpit",
      description: "After finishing the fight you stumble upon a cooking pit used by Orcs. It smells awful but seems to contain something potentially useful.",
      actions: vec![
        Action {
          caption: "Investigate the pit carefully",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: ActionResult::Result {
            label: "You carefully sift through and discover several untouched healing potions hidden at the corners.",
            consequences: vec![
              CoupleOfPotionsToHero,
              OnePotionToAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "You find a potion, but the lingering nauseating odor makes you sick.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Your careless handling causes you to slip into the pit, injuring yourself.",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroLCK
            ]
          }
        },
        Action {
          caption: "Kick over the pit in disgust",
          attribute_check: vec![
            STR
          ],
          success: ActionResult::Result {
            label: "You kick over the pit, impressively scattering debris, unveiling a cleverly concealed stash of healing goods.",
            consequences: vec![
              OnePotionToAll,
              BonusToHeroSTR
            ]
          },
          partial_success: ActionResult::Result {
            label: "You kick the pit but twist your ankle on a hidden kettle, though a single potion rolls free.",
            consequences: vec![
              OnePotionToHero,
              TraumaToHeroAGL
            ]
          },
          failure: ActionResult::Result {
            label: "You kick awkwardly, scattering hot embers onto yourself and your allies.",
            consequences: vec![
              MediumDamageToAll
            ]
          }
        },
        Action {
          caption: "Move on without touching the pit",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "The terrible smell convinces you nothing good can come from this pit. You wisely move on.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Quickly grab whatever you can",
          attribute_check: vec![
            AGL,
            STA
          ],
          success: ActionResult::Result {
            label: "You swiftly snatch several potions from the edge without even getting dirty.",
            consequences: vec![
              CoupleOfPotionsToHero,
              LvlUpHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You manage to grab a potion, but you stumble and slightly burn yourself with hot embers.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "You slip badly in your haste, getting fully coated in orc cooking refuse and bruising yourself badly.",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroSTA
            ]
          }
        }
      ]
    },
    Event {
      caption: "Hidden Orc Ambush",
      description: "Sounds of heavy breathing reveal one Orc survived and pretended to be dead. He leaps up, ambushing your heroes!",
      actions: vec![
        Action {
          caption: "Fight the Orc aggressively",
          attribute_check: vec![
            STR,
            AGL
          ],
          success: ActionResult::Result {
            label: "Your swift reaction quickly defeats the surviving Orc, fortifying your resolve.",
            consequences: vec![
              BonusToHeroSTR,
              BonusToHeroAGL
            ]
          },
          partial_success: ActionResult::Result {
            label: "You defeat the Orc but not before receiving some injuries.",
            consequences: vec![
              SmallDamageToHero,
              BonusToHeroSTR
            ]
          },
          failure: ActionResult::Result {
            label: "The Orc lands a devastating blow before being subdued.",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroSTA
            ]
          }
        },
        Action {
          caption: "Dodge and counter-attack precisely",
          attribute_check: vec![
            AGL,
            INT
          ],
          success: ActionResult::Result {
            label: "You dodge elegantly and deliver an accurate counter-blow, learning valuable lessons from combat.",
            consequences: vec![
              LvlUpHero,
              DoubleBonusToHeroAGL
            ]
          },
          partial_success: ActionResult::Result {
            label: "You dodge partially but still suffer a minor wound before defeating the Orc.",
            consequences: vec![
              SmallDamageToHero,
              BonusToHeroAGL
            ]
          },
          failure: ActionResult::Result {
            label: "You misjudge your move and get hit badly.",
            consequences: vec![
              MediumDamageToHero,
              TraumaToHeroINT
            ]
          }
        },
        Action {
          caption: "Shield the party from harm",
          attribute_check: vec![
            STA
          ],
          success: ActionResult::Result {
            label: "Your stalwart defense prevents injuries and reinforces the team's confidence.",
            consequences: vec![
              BonusToHeroSTA,
              HealAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "You successfully block most damage but are injured lightly.",
            consequences: vec![
              HealHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Your shield fails, causing multiple injuries within the party.",
            consequences: vec![
              MediumDamageToAll
            ]
          }
        },
        Action {
          caption: "Leap back and escape injury",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You decide quickly to avoid risking injury and withdraw safely as others defeat the Orc.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Wounded Innkeeper Found",
      description: "After clearing the enemy outpost, a wounded innkeeper is found tied up and pleading for help.",
      actions: vec![
        Action {
          caption: "Heal the innkeeper",
          attribute_check: vec![
            INT
          ],
          success: ActionResult::Result {
            label: "Your medical skills heal the innkeeper quickly, who gratefully rewards your kindness.",
            consequences: vec![
              OnePotionToAll,
              BonusToAllINT
            ]
          },
          partial_success: ActionResult::Result {
            label: "You stabilize the innkeeper; he rewards you modestly before resting.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Your attempt worsens his injuries. The locals aren't pleased.",
            consequences: vec![
              TraumaToHeroINT
            ]
          }
        },
        Action {
          caption: "Escort innkeeper to safety",
          attribute_check: vec![
            STA,
            AGL
          ],
          success: ActionResult::Result {
            label: "You successfully escort him out quickly and safely, gaining townsfolk gratitude.",
            consequences: vec![
              LvlUpAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "You escort him to safety, narrowly escaping threats; slight injury incurred.",
            consequences: vec![
              SmallDamageToHero,
              BonusToHeroSTA
            ]
          },
          failure: ActionResult::Result {
            label: "You attract enemy attention while escorting the innkeeper, causing harm to the party.",
            consequences: vec![
              MediumDamageToAll
            ]
          }
        },
        Action {
          caption: "Ignore and move on",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You leave the innkeeper, feeling slightly guilty but conserving resources.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Pressure the innkeeper for information",
          attribute_check: vec![
            STR,
            LCK
          ],
          success: ActionResult::Result {
            label: "He reluctantly provides strategic knowledge about Orc movements.",
            consequences: vec![
              BonusToAllLCK
            ]
          },
          partial_success: ActionResult::Result {
            label: "He gives limited information, but resents your brutal approach.",
            consequences: vec![
              TraumaToHeroLCK,
              BonusToHeroINT
            ]
          },
          failure: ActionResult::Result {
            label: "The innkeeper fainted due to fear, providing no useful insights.",
            consequences: vec![
              TraumaToAllLCK
            ]
          }
        }
      ]
    },
    Event {
      caption: "Hidden Orc Stash",
      description: "After clearing the area, you find a crudely-concealed stash among Orc belongings.",
      actions: vec![
        Action {
          caption: "Carefully inspect the stash",
          attribute_check: vec![
            INT,
            AGL
          ],
          success: ActionResult::Result {
            label: "You skillfully examine and open the stash, finding useful potions hidden by the Orcs.",
            consequences: vec![
              CoupleOfPotionsToHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You awkwardly open the stash, obtaining only part of the loot and slightly injuring yourself.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Your careless attempt triggers a booby trap, hurting you.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Brute force open the stash",
          attribute_check: vec![
            STR
          ],
          success: ActionResult::Result {
            label: "You viciously smash open the stash, scattering its beneficial contents.",
            consequences: vec![
              OnePotionToAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "Your forceful approach cracks the stash open, injuring yourself slightly amidst flying debris, but you snag a potion.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "The stash resists your efforts and injures you badly during your attempt.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Carry the stash unopened back to camp",
          attribute_check: vec![
            STR,
            STA
          ],
          success: ActionResult::Result {
            label: "You haul the heavy stash successfully, strengthening yourself and allowing the entire team to share the loot.",
            consequences: vec![
              BonusToHeroSTR,
              HealAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "The stash slips suddenly, injuring you, but you gain valuable experience.",
            consequences: vec![
              TraumaToHeroSTR,
              LvlUpHero
            ]
          },
          failure: ActionResult::Result {
            label: "You drop the heavy stash disastrously, harming the entire team as vials shatter everywhere.",
            consequences: vec![
              MediumDamageToAll
            ]
          }
        },
        Action {
          caption: "Ignore the stash, it's probably worthless",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "Deciding it's safer not to meddle, you move along without risk.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Surviving Tavernkeeper",
      description: "Amid the Orc mess, you find a frightened tavernkeeper trapped in a barrel.",
      actions: vec![
        Action {
          caption: "Assist the tavernkeeper carefully",
          attribute_check: vec![
            AGL,
            INT
          ],
          success: ActionResult::Result {
            label: "You rescue the tavernkeeper safely; in gratitude, they offer healing potions.",
            consequences: vec![
              OnePotionToAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "You clumsily help the tavernkeeper out, slightly injuring yourself as they stumble out but still receive a thank-you potion.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "You trip, hurting both you and the tavernkeeper, losing any chance at reward.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Smash open the barrel",
          attribute_check: vec![
            STR
          ],
          success: ActionResult::Result {
            label: "Your quick action frees the grateful tavernkeeper instantly, rewarding the entire group.",
            consequences: vec![
              HealAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "Your aggressive approach bruises the tavernkeeper slightly, but they're alright and reward you modestly.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "The barrel collapses roughly, injuring the tavernkeeper and yourself.",
            consequences: vec![
              MediumDamageToAll
            ]
          }
        },
        Action {
          caption: "Transport the barrel back to town intact",
          attribute_check: vec![
            STA,
            STR
          ],
          success: ActionResult::Result {
            label: "Back at town, your hard work pays off. The tavernkeeper rewards you and your endurance shines through.",
            consequences: vec![
              HealAll,
              BonusToHeroSTA
            ]
          },
          partial_success: ActionResult::Result {
            label: "You strain yourself, gaining experience but slightly injuring yourself during the journey.",
            consequences: vec![
              TraumaToHeroSTA,
              LvlUpHero
            ]
          },
          failure: ActionResult::Result {
            label: "Transporting the barrel becomes disastrous when you drop it, injuring the party and angering residents.",
            consequences: vec![
              MediumDamageToAll
            ]
          }
        },
        Action {
          caption: "Leave the tavernkeeper. They’ll probably climb out eventually.",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "Deciding they can handle it themselves, you move on quickly.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Orc's Secret Strength Brew",
      description: "You encounter a mysterious Orc-brewed vial labeled with strange runes.",
      actions: vec![
        Action {
          caption: "Drink the brew quickly",
          attribute_check: vec![
            STA
          ],
          success: ActionResult::Result {
            label: "Its taste is foul, but you feel immensely strengthened!",
            consequences: vec![
              DoubleBonusToHeroSTR
            ]
          },
          partial_success: ActionResult::Result {
            label: "It burns painfully, but afterwards you feel somewhat stronger.",
            consequences: vec![
              BonusToHeroSTR,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "The drink violently disagrees with you, severely weakening you.",
            consequences: vec![
              TraumaToHeroSTR
            ]
          }
        },
        Action {
          caption: "Analyze the vial",
          attribute_check: vec![
            INT
          ],
          success: ActionResult::Result {
            label: "You expertly discover and harness the vial's powerful enhancing effects.",
            consequences: vec![
              BonusToAllSTR
            ]
          },
          partial_success: ActionResult::Result {
            label: "Your insight partially unleashes the brew's potential, but also disrupts your concentration.",
            consequences: vec![
              BonusToHeroSTR,
              TraumaToHeroINT
            ]
          },
          failure: ActionResult::Result {
            label: "Misinterpreting the runes, you are beset by a sudden dizziness.",
            consequences: vec![
              TraumaToHeroINT
            ]
          }
        },
        Action {
          caption: "Discard the suspicious vial",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You choose safety and discard the vial safely.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Keep it for later",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You secure the vial for future investigation.",
            consequences: vec![
              OnePotionToHero
            ]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Captured Tavern Owner",
      description: "With the Orcs defeated, faint sounds reveal a surviving, imprisoned tavern owner locked in a hidden cage.",
      actions: vec![
        Action {
          caption: "Free the frightened tavern owner immediately",
          attribute_check: vec![
            STR,
            STA
          ],
          success: ActionResult::Result {
            label: "You wrench open the cage effortlessly, earning gratitude and ale from the rescued owner.",
            consequences: vec![
              OnePotionToAll,
              LvlUpHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You manage to open the cage, but strain your muscles in the process.",
            consequences: vec![
              OnePotionToHero,
              TraumaToHeroSTA
            ]
          },
          failure: ActionResult::Result {
            label: "The cage lock is tougher than it looks. Your unsuccessful attempt drains you physically.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Call out to reassure the trapped owner, wait for tools",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "Your reassuring calls prevent panic. Soon, tools arrive, and the owner is freed safely.",
            consequences: vec![
              HealHero
            ]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Search the area for keys",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: ActionResult::Result {
            label: "Sharp eyes and luck lead you straight to the keys hidden among Orc possessions.",
            consequences: vec![
              BonusToHeroINT,
              OnePotionToHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You find the keys eventually, but not before exhausting yourself.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "You find nothing of value and waste precious time and effort in your search.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Ignore the cries—probably a leftover Orc prank",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You decide to move on, haunted briefly by regretful thoughts.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Hidden Ale Cache",
      description: "You discover barrels of ale hidden by the Orcs, likely looted from the town's taverns.",
      actions: vec![
        Action {
          caption: "Carefully examine the barrels",
          attribute_check: vec![
            INT,
            LCK
          ],
          success: ActionResult::Result {
            label: "You realize these barrels contain ales with healing herbs. Score!",
            consequences: vec![
              HealAll,
              OnePotionToAll
            ]
          },
          partial_success: ActionResult::Result {
            label: "You hastily examine the barrels. Some good ale found but you sprain a wrist opening a stubborn barrel.",
            consequences: vec![
              HealHero,
              TraumaToHeroAGL
            ]
          },
          failure: ActionResult::Result {
            label: "You're clumsy, breaking a barrel and cutting yourself on the shattered wood.",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Have a quick taste test",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "Tastes fantastic! Refreshing ale revitalizes your whole squad.",
            consequences: vec![
              HealAll
            ]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Destroy the barrels—could be poisoned",
          attribute_check: vec![
            STR
          ],
          success: ActionResult::Result {
            label: "You smash the barrels heroically, noticing hidden potions among the ale.",
            consequences: vec![
              CoupleOfPotionsToHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You destroy barrels but slip in the mess, injuring your pride and body.",
            consequences: vec![
              OnePotionToHero,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "You injure yourself attempting to smash strong barrels; they remain intact, taunting your ineptitude",
            consequences: vec![
              MediumDamageToHero
            ]
          }
        },
        Action {
          caption: "Leave barrels untouched",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You're not taking risks. You wisely leave the barrels behind.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Ambush from Above",
      description: "Just as you claim victory over Orcs, sneaky Goblin allies strike from rooftop positions!",
      actions: vec![
        Action {
          caption: "Swiftly Evade",
          attribute_check: vec![
            AGL,
            LCK
          ],
          success: ActionResult::Result {
            label: "Quick reflexes carry you clear of danger, turning the tables on the Goblins.",
            consequences: vec![
              BonusToHeroAGL,
              LvlUpHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You evade, but not quickly enough—a Goblin's thrown pebble bruises you.",
            consequences: vec![
              SmallDamageToHero,
              BonusToHeroAGL
            ]
          },
          failure: ActionResult::Result {
            label: "You're too slow; Goblins shower you with painful stones from above.",
            consequences: vec![
              MediumDamageToAll
            ]
          }
        },
        Action {
          caption: "Find immediate cover",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "Your quick thinking avoids taking more damage.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Forgotten Weapon",
      description: "In the aftermath, you spot an unusually well-crafted weapon lying under Orc remains.",
      actions: vec![
        Action {
          caption: "Carefully pick up the weapon",
          attribute_check: vec![
            INT
          ],
          success: ActionResult::Result {
            label: "You identify the weapon as finely crafted and balanced, instantly improving your combat ability.",
            consequences: vec![
              BonusToHeroSTR,
              LvlUpHero
            ]
          },
          partial_success: ActionResult::Result {
            label: "You grab the weapon but nick yourself on its sharp edges.",
            consequences: vec![
              BonusToHeroSTR,
              SmallDamageToHero
            ]
          },
          failure: ActionResult::Result {
            label: "Your handling activates a hidden blade mechanism that injures you severely.",
            consequences: vec![
              CriticalDamageToHero
            ]
          }
        }
      ]
    }
  ]
}
}