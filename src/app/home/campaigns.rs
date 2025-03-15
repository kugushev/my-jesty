use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

pub struct Campaigns {
    campaigns: Vec<String>,
}

impl Default for Campaigns {
    fn default() -> Self {
        Self {
            campaigns: vec![
                "Green Invaders".to_string(),
                "Darkest Age".to_string(),
                "Homecoming".to_string(),
                "Mercenaries".to_string(),
                "The Game of Kingdoms".to_string()
            ],
        }
    }
}

impl Campaigns {
    pub fn names(&self) -> &[String] {
        self.campaigns.as_slice()
    }
}
