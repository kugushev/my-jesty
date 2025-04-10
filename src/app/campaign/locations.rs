use crate::app::campaign::location::Location;
use crate::app::campaign::location_kind::LocationKind;
use crate::app::common::io::open_text_file;
use crate::app::event::Event;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Locations {
    locations: Vec<Location>,
}

impl Locations {
    pub fn empty() -> Locations {
        Locations {
            locations: vec![Location::empty()],
        }
    }

    pub fn load(root: &str) -> Option<Locations> {
        let path = format!("{}/locations.json", root);
        if let Some(json) = open_text_file(&path) {
            match serde_json::from_str::<Locations>(&json) {
                Ok(locations) => Some(locations),
                Err(err) => {
                    println!("Error deserializing locations {err}");
                    None
                }
            }
        } else {
            None
        }

        // todo: validate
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
                        println!("VERR: No enemies found in location {}", location.id());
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
