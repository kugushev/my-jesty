use crate::app::campaign::location::Location;
use crate::app::campaign::location_kind::LocationKind;
use alloc::vec::Vec;
use alloc::vec;

#[derive(Clone)]
pub struct Locations {
    pub locations: Vec<Location>,
}

impl Locations {
    pub fn empty() -> Locations {
        Locations {
            locations: vec![Location::empty()],
        }
    }

    pub fn len(&self) -> usize {
        self.locations.len()
    }

    pub fn items(&self) -> &[Location] {
        self.locations.as_slice()
    }

    pub fn validate(&self) {
        if self.locations.is_empty() {
            println!("VERR: No locations found");
        }

        let mut home_found = false;
        let mut hostile_found = false;

        for location in self.locations.iter() {
            match location.kind() {
                LocationKind::Home => {
                    home_found = true;
                    continue;
                }
                LocationKind::Hostile => {
                    hostile_found = true;
                    if location.enemies().is_empty() {
                        println!("VERR: No enemies found in location {}", location.name());
                    }
                }
            }
        }

        if !home_found {
            println!("VERR: No home location found");
        }

        if !hostile_found {
            println!("VERR: No hostile locations found");
        }
    }
}
