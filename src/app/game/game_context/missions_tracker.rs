use crate::app::campaign::mission::{Mission, MissionId};
use crate::app::campaign::Campaign;
use crate::app::game::game_context::next_mission::NextMission;



pub(super) struct MissionsTracker {
    current_mission_id: MissionId,
}

impl MissionsTracker {
    pub(crate) fn new(first_mission: MissionId) -> Self {
        Self {
            current_mission_id: first_mission,
        }
    }

    pub fn current<'campaign>(&self, campaign: &'campaign Campaign) -> &'campaign Mission {
        campaign
            .get_mission(self.current_mission_id)
            .expect("No mission found")
    }

    pub fn complete_success(&mut self, campaign: &Campaign) -> NextMission {
        let current = self.current(campaign);
        let next = current.next_mission_success();
        self.handle_next_mission(next, campaign, NextMission::Victory)
    }

    pub fn complete_failure(&mut self, campaign: &Campaign) -> NextMission {
        let current = self.current(campaign);
        let next = current.next_mission_failure();
        self.handle_next_mission(next, campaign, NextMission::GameOver)
    }

    fn handle_next_mission(
        &mut self,
        next: MissionId,
        campaign: &Campaign,
        default: NextMission,
    ) -> NextMission {
        if next.is_victory() {
            return NextMission::Victory;
        }
        if next.is_game_over() {
            return NextMission::GameOver;
        }

        let next_mission = campaign.get_mission(next);
        if next_mission.is_some() {
            self.current_mission_id = next;
            return NextMission::Mission;
        }

        println!(
            "No mission found with id {:?}, consider default",
            self.current_mission_id
        );

        default
    }
}
