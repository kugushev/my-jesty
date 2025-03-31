use crate::app::campaign::green_invaders_old::green_invaders_old;
use crate::app::campaign::Campaign;
use alloc::vec;
use alloc::vec::Vec;

pub struct CampaignsRegistry {
    campaigns: Vec<Campaign>,
}

impl Default for CampaignsRegistry {
    fn default() -> Self {
        let mut campaigns = vec![green_invaders_old()];

        for json in Campaign::all_campaigns() {
            if let Some(campaign) = Campaign::deserialize(json) {
                campaigns.push(campaign);
            }
        }

        Self { campaigns }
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
