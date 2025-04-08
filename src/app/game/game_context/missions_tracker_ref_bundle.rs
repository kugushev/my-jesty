use crate::app::campaign::mission::Mission;
use crate::app::campaign::Campaign;
use crate::app::game::game_context::missions_tracker::MissionsTracker;
use crate::app::game::game_context::next_mission::NextMission;

pub struct MissionsTrackerRefBundle<'tracker, 'campaign> {
    tracker: &'tracker mut MissionsTracker,
    campaign: &'campaign Campaign,
}

impl<'tracker, 'campaign> MissionsTrackerRefBundle<'tracker, 'campaign> {
    pub(super) fn new(
        tracker: &'tracker mut MissionsTracker,
        campaign: &'campaign Campaign,
    ) -> Self {
        Self { tracker, campaign }
    }

    pub fn current(&self) -> &'campaign Mission {
        self.tracker.current(self.campaign)
    }

    pub fn complete_success(&mut self) -> NextMission {
        self.tracker.complete_success(self.campaign)
    }

    pub fn complete_failure(&mut self) -> NextMission {
        self.tracker.complete_failure(self.campaign)
    }
}
