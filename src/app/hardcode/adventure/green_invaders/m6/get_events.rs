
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
      caption: "Goblin Secret Stash",
      description: "After defeating all enemies, you stumble across a poorly hidden goblin stash filled with various bottles and trinkets.",
      actions: vec![
        Action {
          caption: "Inspect the stash cautiously",
          attribute_check: vec![INT, LCK],
          success: ActionResult::Result {
            label: "Your sharp eyes reveal a hidden compartment filled with potions and a map!",
            consequences: vec![CoupleOfPotionsToHero, BonusToHeroINT]
          },
          partial_success: ActionResult::Result {
            label: "You find a single useful potion but trigger a minor explosion.",
            consequences: vec![OnePotionToHero, SmallDamageToHero]
          },
          failure: ActionResult::Result {
            label: "The hidden cache explodes with traps, injuring you badly.",
            consequences: vec![MediumDamageToHero]
          }
        },
        Action {
          caption: "Smash it open harshly",
          attribute_check: vec![STR],
          success: ActionResult::Result {
            label: "You smash the stash into pieces, scattering several potions safely into reach.",
            consequences: vec![OnePotionToAll]
          },
          partial_success: ActionResult::Result {
            label: "You manage to grab one potion, but shards hurt your hands.",
            consequences: vec![OnePotionToHero, SmallDamageToHero]
          },
          failure: ActionResult::Result {
            label: "You accidentally detonate a hidden explosive trap.",
            consequences: vec![MediumDamageToHero]
          }
        },
        Action {
          caption: "Carefully carry it back to camp",
          attribute_check: vec![STA, AGL],
          success: ActionResult::Result {
            label: "You brilliantly carry the stash to safety; everyone enjoys the spoils comfortably.",
            consequences: vec![CoupleOfPotionsToHero, HealAll]
          },
          partial_success: ActionResult::Result {
            label: "You manage to salvage one potion, but strain your muscles carrying the heavy stash.",
            consequences: vec![OnePotionToHero, TraumaToHeroSTA]
          },
          failure: ActionResult::Result {
            label: "You drop the stash on your foot—a painful lesson learned.",
            consequences: vec![MediumDamageToHero, TraumaToHeroAGL]
          }
        },
        Action {
          caption: "Ignore goblin junk",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "It looked worthless anyway—best not to waste time.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Captured Villager in Cage",
      description: "You discover a cage where villagers have been captured by goblins—clearly terrified yet grateful for rescue.",
      actions: vec![
        Action {
          caption: "Unlock cage quietly",
          attribute_check: vec![AGL, INT],
          success: ActionResult::Result {
            label: "Prisoners freed quickly and quietly provide invaluable advice.",
            consequences: vec![BonusToAllINT]
          },
          partial_success: ActionResult::Result {
            label: "You free the villagers, but the complex lock injures your hands.",
            consequences: vec![SmallDamageToHero, BonusToHeroLCK]
          },
          failure: ActionResult::Result {
            label: "You trigger a rusty trap, injuring yourself severely.",
            consequences: vec![CriticalDamageToHero]
          }
        },
        Action {
          caption: "Break the lock forcefully",
          attribute_check: vec![STR],
          success: ActionResult::Result {
            label: "Your strength inspires prisoners and enhances your reputation greatly.",
            consequences: vec![LvlUpHero]
          },
          partial_success: ActionResult::Result {
            label: "You rescue the villagers but strain your muscles from the effort.",
            consequences: vec![TraumaToHeroSTR, BonusToHeroSTA]
          },
          failure: ActionResult::Result {
            label: "You badly injure yourself while breaking the sturdy lock.",
            consequences: vec![MediumDamageToHero]
          }
        },
        Action {
          caption: "Leave them for rescue squad",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You leave safely; hopefully help arrives soon.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Give motivational speech before leaving",
          attribute_check: vec![INT, LCK],
          success: ActionResult::Result {
            label: "Your odd speech strangely boosts everyone's morale, including yourself.",
            consequences: vec![BonusToAllLCK]
          },
          partial_success: ActionResult::Result {
            label: "Your half-hearted speech momentarily confuses villagers.",
            consequences: vec![TraumaToHeroINT, BonusToHeroLCK]
          },
          failure: ActionResult::Result {
            label: "Your speech goes horribly wrong, embarrassing you deeply.",
            consequences: vec![TraumaToHeroLCK]
          }
        }
      ]
    },
    Event {
      caption: "Dark Knight Taunt",
      description: "One dying Dark Knight taunts you bitterly, challenging your courage.",
      actions: vec![
        Action {
          caption: "Ignore and walk away",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "You leave the taunt behind, untouched by his rancor.",
            consequences: vec![]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        },
        Action {
          caption: "Answer with wittiness",
          attribute_check: vec![INT, LCK],
          success: ActionResult::Result {
            label: "Your clever comeback earns you tremendous confidence.",
            consequences: vec![DoubleBonusToHeroINT]
          },
          partial_success: ActionResult::Result {
            label: "Your retort only partially silences the knight, causing self-doubt.",
            consequences: vec![BonusToHeroINT, TraumaToHeroLCK]
          },
          failure: ActionResult::Result {
            label: "Your imperfect comeback strengthens the knight's mocking laughter.",
            consequences: vec![TraumaToHeroINT]
          }
        }
      ]
    },
    Event {
      caption: "Orc Commander’s Treasure Chest",
      description: "An ornate treasure chest is visible behind the defeated Orc Commander’s throne.",
      actions: vec![
        Action {
          caption: "Open carefully",
          attribute_check: vec![AGL, LCK],
          success: ActionResult::Result {
            label: "Chest contains excellent treasures!",
            consequences: vec![OnePotionToAll, LvlUpHero]
          },
          partial_success: ActionResult::Result {
            label: "A trap lightly wounds you, but you secure one potion.",
            consequences: vec![OnePotionToHero, SmallDamageToHero]
          },
          failure: ActionResult::Result {
            label: "A nasty trap severely damages you.",
            consequences: vec![CriticalDamageToHero]
          }
        }
      ]
    },
    Event {
      caption: "Goblin Fireworks Stash",
      description: "You find colorful fireworks gathering dust—perhaps useful.",
      actions: vec![
        Action {
          caption: "Light the fireworks celebrate your victory",
          attribute_check: vec![],
          success: ActionResult::Result {
            label: "The bright display lifts everyone’s spirits!",
            consequences: vec![BonusToAllLCK]
          },
          partial_success: ActionResult::None,
          failure: ActionResult::None
        }
      ]
    },
    Event {
      caption: "Abandoned Weapon Rack",
      description: "An old weapon rack remains intact.",
      actions: vec![
        Action {
          caption: "Search carefully",
          attribute_check: vec![INT, LCK],
          success: ActionResult::Result {
            label: "You discover superior, forgotten weapons.",
            consequences: vec![BonusToAllSTR]
          },
          partial_success: ActionResult::Result {
            label: "You find rusty weapons and accidentally get a minor cut.",
            consequences: vec![BonusToHeroSTR, SmallDamageToHero]
          },
          failure: ActionResult::Result {
            label: "You injure yourself reaching carelessly through rusted metal.",
            consequences: vec![MediumDamageToHero]
          }
        }
      ]
    }
  ]
}
}