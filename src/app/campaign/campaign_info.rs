use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use core::fmt::Display;

#[derive(Copy, Clone)]
pub enum CampaignInfo {
    GreenInvaders,
    DarkestAge,
    Homecoming,
    Mercenaries,
}

impl Display for CampaignInfo {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            CampaignInfo::GreenInvaders => write!(f, "Green Invaders"),
            CampaignInfo::DarkestAge => write!(f, "Darkest Age"),
            CampaignInfo::Homecoming => write!(f, "Homecoming"),
            CampaignInfo::Mercenaries => write!(f, "Mercenaries"),
        }
    }
}

const ROOT: &str = "assets/text/campaigns/";

impl CampaignInfo {
    pub fn path(&self) -> String {
        match self {
            CampaignInfo::GreenInvaders => format!("{ROOT}GreenInvaders.json"),
            CampaignInfo::DarkestAge => format!("{ROOT}DarkestAge.json"),
            CampaignInfo::Homecoming => format!("{ROOT}Homecoming.json"),
            CampaignInfo::Mercenaries => format!("{ROOT}Mercenaries.json"),
        }
    }
}
