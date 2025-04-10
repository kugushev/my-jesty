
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
      name: "Moruvia’s Shattered Gate",
      description: "Once a stout defense, Moruvia’s gates now lie splintered and open, the site of earlier desperate battles. Here, you steel yourself for your final push or ultimate folly.",
      enemies: vec![]
    },
    Location {
      kind: Hostile,
      name: "Ruined Marketplace",
      description: "Covered in fallen awnings and broken goods, the market is now bustling with Orcs debating loudly about new eating guidelines, oblivious to your approach.",
      enemies: vec![
        EnemyInLocation {
          kind: Orc,
          count: 3
        },
        EnemyInLocation {
          kind: Goblin,
          count: 2
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Wrecked Courtyard",
      description: "Once lush gardens now trampled into mud pits, Dark Knights patrol proudly rehearsing grandiose speeches about virtue and villainy, eager to prove themselves superior.",
      enemies: vec![
        EnemyInLocation {
          kind: DarkKnight,
          count: 2
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Great Hall of Moruvia",
      description: "The large central hall which once symbolized peace and unity, now the grim headquarters from which the Green Invaders plan dominance. Your final stand waits within these battered stone walls.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 4
        },
        EnemyInLocation {
          kind: Orc,
          count: 3
        },
        EnemyInLocation {
          kind: DarkKnight,
          count: 2
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Outer Gardens",
      description: "Previously pristine flower beds are now stages for overly loud Dark Knights valiantly rehearsing speeches about impending glorious victory.",
      enemies: vec![
        EnemyInLocation {
          kind: DarkKnight,
          count: 2
        },
        EnemyInLocation {
          kind: Goblin,
          count: 3
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Library of Lost Hopes",
      description: "Once home to ancient tomes, now a gathering place where Orcs confidently dictate rules of conquest to cowering villagers.",
      enemies: vec![
        EnemyInLocation {
          kind: Orc,
          count: 4
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Crumbled Barracks",
      description: "The soldiers' quarters lie in ruin, weapons strewn about carelessly while joyful Goblins mock fight among the wreckage.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 5
        }
      ]
    }
  ]
}



}