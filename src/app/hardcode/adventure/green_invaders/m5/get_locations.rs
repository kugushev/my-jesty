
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
      name: "Moruvia Central Plaza",
      description: "The chaotic heart of Moruvia, now barricaded hastily by villagers. This central point buzzes with anxious preparations and hopeful glances as townsfolk brace for the Green Offensive's final wave.",
      enemies: vec![]
    },
    Location {
      kind: Hostile,
      name: "Broken Shield Tavern",
      description: "A beloved watering hole, now overtaken by a rowdy goblin drinking party. Stools and bottles become unlikely weapons as goblins celebrate prematurely.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 8
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Old Cemetery Gate",
      description: "Creaky metal gates swing idly over crumbling gravestones. Dark Knights have set their camp here, reciting horrors of poetic honor to unwilling participants.",
      enemies: vec![
        EnemyInLocation {
          kind: DarkKnight,
          count: 2
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Orc Siege Camp",
      description: "An improvised camp hastily constructed from bits of wreckage. Baffled Orcs pace angrily, irritated further by ill-fitting backward pants.",
      enemies: vec![
        EnemyInLocation {
          kind: Orc,
          count: 5
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Ruined Watchtower",
      description: "A once-proud strategic building, now reduced to rubble and debris. The Goblin Warlord has occupied this location, coordinating the final siege on Moruvia.",
      enemies: vec![
        EnemyInLocation {
          kind: Orc,
          count: 6
        },
        EnemyInLocation {
          kind: DarkKnight,
          count: 5
        },
        EnemyInLocation {
          kind: Goblin,
          count: 1
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Forest Outskirts",
      description: "A shadowy grove at Moruvia's edge, now sheltering frustrated Orcs attempting stealth, unaware their loud complaints are clearly audible.",
      enemies: vec![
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
      name: "Moruvia Stables",
      description: "Horses running wild, panicked by chaotic goblins who experiment with terrible attempts at riding and jousting.",
      enemies: vec![
        EnemyInLocation {
          kind: Goblin,
          count: 5
        },
        EnemyInLocation {
          kind: Orc,
          count: 3
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Dark Knight's Arena",
      description: "A solemn circle of stone columns serving as an arena, where Dark Knights rehearse their grandiose speeches and elegant sword poses, oblivious to the world around them.",
      enemies: vec![
        EnemyInLocation {
          kind: DarkKnight,
          count: 2
        }
      ]
    }
  ]
}
}