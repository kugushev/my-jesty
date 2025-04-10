
use crate::app::campaign::enemy_in_location::EnemyInLocation;
use crate::app::campaign::enemy_kind::EnemyKind::*;
use crate::app::campaign::location::Location;
use crate::app::campaign::location_kind::LocationKind::*;
use crate::app::campaign::locations::Locations;
use alloc::vec;

pub fn get_locations() -> Locations {
    Locations {
  locations: vec![
    Location {
      kind: Home,
      name: "Moruvia Central Fountain",
      description: "This ornate stone fountain once babbled peacefully, now clogged and defaced by Goblins eager to disrupt the town's serenity. A suitable place to begin your path to redemption.",
      enemies: vec![]
    },
    Location {
      kind: Hostile,
      name: "The Apothecary’s Hut",
      description: "Shelves filled with rare potions lie overturned, and clouds of mysterious smoke float out the broken windows. Goblins inside are gleefully mixing dangerous ingredients at random.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 3
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "The Town Watch Post",
      description: "Usually guarded diligently, the post is now embarrassingly occupied by Goblins who wear helmets too large for their small heads, mockingly patrolling the perimeter.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 4
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Hedge Maze Garden",
      description: "A once-peaceful attraction now transformed by Goblins into a malevolent maze filled with silly ambushes and annoying traps.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 4
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Abandoned Church",
      description: "An ancient, crumbling sanctuary that now serves as a makeshift center for Goblin mischief. Here their leader orchestrates havoc with sinister glee.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 5
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Moruvia Graveyard",
      description: "Quietly eerie in darker times, it now hosts Goblins performing theatrical parodies of funerals and desecrating monuments irreverently.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 3
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Moruvia Library",
      description: "Archives and tomes of knowledge lie scattered chaotically, pages torn by Goblins laughing hysterically at their own crude graffiti and terrible illustrations.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 2
        }
      ]
    }
  ]
}
}