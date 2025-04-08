use crate::app::campaign::location::Location;
use crate::app::common::io::open_text_file;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Locations {
    locations: Vec<Location>,
}

impl Locations {
    pub fn load(root: &str) -> Result<Locations, String> {
        let path = format!("{}/locations.json", root);
        let json = open_text_file(&path)?;
        serde_json::from_str::<Locations>(&json).map_err(|e| e.to_string())

        // todo: validate
    }

    pub fn len(&self) -> usize {
        self.locations.len()
    }

    pub fn items(&self) -> &[Location] {
        self.locations.as_slice()
    }
}
