use crate::app::campaign::green_invaders::green_invaders;
use crate::app::campaign::Campaign;
use alloc::vec;
use alloc::vec::Vec;

pub struct CampaignsRegistry {
    campaigns: Vec<Campaign>,
}

impl Default for CampaignsRegistry {
    fn default() -> Self {
        Self {
            campaigns: vec![green_invaders()],
        }
    }
}

// "Green Invaders".to_string(),
// "Darkest Age".to_string(),
// "Homecoming".to_string(),
// "Mercenaries".to_string(),
// "The Game of Kingdoms".to_string()

impl CampaignsRegistry {
    pub fn campaigns(&self) -> &[Campaign] {
        &self.campaigns[..]
    }
}
