use crate::app::campaign::enemy_in_location::EnemyInLocation;
use crate::app::campaign::location_kind::LocationKind;
use alloc::vec;
use alloc::vec::Vec;

#[derive(Clone)]
pub struct Location {
    pub kind: LocationKind,
    pub name: &'static str,
    pub description: &'static str,
    pub enemies: Vec<EnemyInLocation>,
}

#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Debug)]
pub struct LocationId(i32);

impl Location {
    pub fn empty() -> Location {
        Location {
            kind: LocationKind::Home,
            name: "Camp placeholder",
            description: "Camp, that used if there are some problems with loading locations",
            enemies: vec![],
        }
    }

    pub fn kind(&self) -> LocationKind {
        self.kind
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn enemies(&self) -> &Vec<EnemyInLocation> {
        &self.enemies
    }
}
