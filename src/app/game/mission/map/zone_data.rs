use crate::app::campaign::CampaignMissionZone;
use crate::app::game::mission::map::zone::Zone;

pub struct ZoneData(Zone, CampaignMissionZone);

impl ZoneData {
    pub(super) fn new(zone: Zone, data: CampaignMissionZone) -> Self {
        Self(zone, data)
    }

    pub fn zone(&self) -> Zone {
        self.0
    }
    pub fn data(&self) -> &CampaignMissionZone {
        &self.1
    }
}
