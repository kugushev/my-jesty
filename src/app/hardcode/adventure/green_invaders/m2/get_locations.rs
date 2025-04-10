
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
      name: "Moruvia Central Tavern",
      description: "Once lively and overflowing with ale and laughter, now eerily deserted. The Orcs have raided taverns relentlessly, leaving only overturned tables and shattered mugs. It's the ideal place to begin reclaiming Moruvia's ale supply.",
      enemies: vec![]
    },
    Location {
      kind: Hostile,
      name: "Market Square Fountain",
      description: "At the heart of Moruvia, the town's iconic stone fountain provides fresh water to thirsty townsfolk, now being defiled by Goblins splashing gleefully, oblivious to approaching heroes.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 5
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Ale Storage Warehouse",
      description: "A sturdy building once filled with barrels of beer. Orcs have broken in, sampling the town's finest selection while angrily guarding their newfound treasure trove.",
      enemies: vec![
        EnemyInLocation {
          kind: Orc,
          count: 2
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Butcher's Street",
      description: "The once prosperous street lined with delectable smoked meats now reeks as Orcs hungrily devour half-cooked haunches and chase fleeing citizens.",
      enemies: vec![
        EnemyInLocation {
          kind: Orc,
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
      name: "The Rusted Axe Inn",
      description: "Famous for its strong ales and stronger barfights, this tavern is now the Orc leader's favorite haunt. Crates are smashed; the air reeks of spilled beer, and Orcs are loudly boasting of their conquests.",
      enemies: vec![
        EnemyInLocation {
          kind: Orc,
          count: 5
        },
        EnemyInLocation {
          kind: Goblin,
          count: 6
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Brewmaster's Cottage",
      description: "Home to Moruvia's most renowned ale expert—now occupied by Orcs disrespectfully sampling his rare brews, oblivious to subtle flavors, only concerned with their next pint.",
      enemies: vec![
        EnemyInLocation {
          kind: Orc,
          count: 3
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Drunken Road Alley",
      description: "This small, tight alleyway near the tavern district usually hosts bar patrons stumbling home. Goblins and Orcs temporarily share cheerful camaraderie here, making trouble together.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 3
        },
        EnemyInLocation {
          kind: Orc,
          count: 1
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Moruvia Stables",
      description: "Typically peaceful stalls housing horses, now in chaos with frightened animals neighing as Goblins chase chickens and ride unwilling ponies.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 3
        }
      ]
    }
  ]
}
}