use crate::app::campaign::enemy_in_location::EnemyInLocation;
use crate::app::campaign::location_kind::LocationKind;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Location {
    id: i32,
    kind: LocationKind,
    name: String,
    description: String,
    enemies: Vec<EnemyInLocation>,
}

#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Debug)]
pub struct LocationId(i32);

impl Location {
    pub fn empty() -> Location {
        Location {
            id: 0,
            kind: LocationKind::Home,
            name: "Camp placeholder".to_string(),
            description: "Camp, that used if thaere are problems with loading locations"
                .to_string(),
            enemies: vec![],
        }
    }

    pub fn id(&self) -> i32 {
        self.id
    }

    pub fn kind(&self) -> LocationKind {
        self.kind
    }

    pub fn enemies(&self) -> &Vec<EnemyInLocation> {
        &self.enemies
    }
}
