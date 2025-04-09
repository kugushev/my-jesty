use crate::app::campaign::location::Location;
use crate::app::common::io::open_text_file;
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
}
