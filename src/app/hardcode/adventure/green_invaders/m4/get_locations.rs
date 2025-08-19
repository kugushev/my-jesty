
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
      name: "Moruvia Town Gate",
      description: "The battered gates of Moruvia, hastily barricaded by terrified guards. From here, your heroes bravely step out to confront the verbose Dark Knights wreaking havoc outside town.",
      enemies: vec![]
    },
    Location {
      kind: Hostile,
      name: "Burning Farmstead",
      description: "Smoky fires flare across fields, illuminating knights debating proper sword poses while ignoring screaming peasants fleeing chaotically.",
      enemies: vec![
        EnemyInLocation {
          kind: Blackguard,
          count: 1
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Knightlord's Encampment",
      description: "A hastily erected command tent flying arrogant banners. From here, the Knights’ unbearably righteous leader directs operations—and endless moralistic speeches.",
      enemies: vec![
        EnemyInLocation {
          kind: Blackguard,
          count: 3
        }
      ]
    },
    Location {
      kind: Hostile,
      name: "Peasant's Meadow",
      description: "Open grassland now scarred by Dark Knights lecturing captured farmers on proper pitchfork technique, oblivious to the farmers' misery.",
      enemies: vec![
        EnemyInLocation {
          kind: Blackguard,
          count: 1
        }
      ]
    }
  ]
}
}