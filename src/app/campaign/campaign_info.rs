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

impl CampaignInfo {
    pub fn root(&self) -> String {
        match self {
            CampaignInfo::GreenInvaders => get_root("Green_Invaders"),
            CampaignInfo::DarkestAge => get_root("Darkest_Age"),
            CampaignInfo::Homecoming => get_root("Homecoming"),
            CampaignInfo::Mercenaries => get_root("Mercenaries"),
        }
    }
}

fn get_root(name: &str) -> String {
    format!("assets/text/campaigns/{name}/")
}
