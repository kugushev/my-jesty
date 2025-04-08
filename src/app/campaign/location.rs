use crate::app::campaign::enemy_in_location::EnemyInLocation;
use crate::app::campaign::location_kind::LocationKind;
use alloc::string::String;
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
    pub fn kind(&self) -> LocationKind {
        self.kind
    }

    pub fn enemies(&self) -> &Vec<EnemyInLocation> {
        &self.enemies
    }
}
