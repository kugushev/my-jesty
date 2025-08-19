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
                name: "Moruvia Town Square",
                description: "The muddy center of Moruvia, typically bustling with dissatisfied merchants, is now quiet, startled silent by goblin antics. It's safe here to rally and plan your next step.",
                enemies: vec![]
            },
            Location {
                kind: Hostile,
                name: "Farmer Elden's Barn",
                description: "An old wooden barn on the outskirts of town, usually filled with cows and chickens. Now overrun by mischievous Goblins chasing terrified livestock.",
                enemies: vec![
                    EnemyInLocation {
                        kind: Goblin,
                        count: 1
                    },
                    EnemyInLocation {
                        kind: Orc,
                        count: 1
                    },
                    EnemyInLocation {
                        kind: Daemon,
                        count: 1
                    },
                    EnemyInLocation {
                        kind: Drow,
                        count: 1
                    },
                    EnemyInLocation {
                        kind: Blackguard,
                        count: 1
                    },
                    EnemyInLocation {
                        kind: Wrath,
                        count: 1
                    }
                ]
            },
            Location {
                kind: Hostile,
                name: "Riverside Market",
                description: "The outdoor stalls are overturned with produce scattered along the muddy riverbanks. Goblins are joyfully tossing fruits at passersby.",
                enemies: vec![
                    EnemyInLocation {
                        kind: Drow,
                        count: 2
                    },
                    EnemyInLocation {
                        kind: Hag,
                        count: 3
                    }                    ,
                    EnemyInLocation {
                        kind: Wrath,
                        count: 5
                    }
                ]
            },
            Location {
                kind: Hostile,
                name: "Old Mill",
                description: "The dusty old mill where the Goblin leader is rumored to hide, mischievously plotting further chaos. This seems to be their temporary headquarters.",
                enemies: vec![
                    EnemyInLocation {
                        kind: Blackguard,
                        count: 3
                    },
                    EnemyInLocation {
                        kind: Wrath,
                        count: 2
                    }
                ]
            },
            Location {
                kind: Hostile,
                name: "Bakery Alley",
                description: "The sweet aroma of baking bread contrasts sharply with Goblins throwing dough at fearful bakers and hiding pies in unfortunate locations.",
                enemies: vec![
                    EnemyInLocation {
                        kind: Wrath,
                        count: 4
                    },
                    EnemyInLocation {
                        kind: Drow,
                        count: 2
                    }
                ]
            },
            Location {
                kind: Hostile,
                name: "Moruvia Blacksmith",
                description: "The forge's fire is spilling sparks while Goblins recklessly wave stolen tools, denting armored plates and gleefully setting minor fires.",
                enemies: vec![
                    EnemyInLocation {
                        kind: Wrath,
                        count: 2
                    }
                ]
            }
        ]
    }
}
