use crate::app::campaign::mission::MissionBuilder;
use crate::app::campaign::Campaign;
use crate::app::hardcode::adventure::green_invaders::get_campaign_info::get_campaign_info;
use crate::app::hardcode::adventure::green_invaders::get_missions::get_missions;
use crate::app::hardcode::adventure::Adventure;
use alloc::vec;

pub mod get_campaign_info;
pub mod get_missions;
pub mod m1;
pub mod m2;
pub mod m3;
pub mod m4;
pub mod m5;
pub mod m6;

pub fn create(adventure: Adventure) -> Campaign {
    let info = get_campaign_info();
    let missions = get_missions();

    let missions = vec![
        MissionBuilder {
            info: missions.missions[0].clone(),
            locations: m1::get_locations::get_locations(),
            events: m1::get_events::get_events(),
        }
        .build(),
        MissionBuilder {
            info: missions.missions[1].clone(),
            locations: m2::get_locations::get_locations(),
            events: m2::get_events::get_events(),
        }
        .build(),
        MissionBuilder {
            info: missions.missions[2].clone(),
            locations: m3::get_locations::get_locations(),
            events: m3::get_events::get_events(),
        }
        .build(),
        MissionBuilder {
            info: missions.missions[3].clone(),
            locations: m4::get_locations::get_locations(),
            events: m4::get_events::get_events(),
        }
        .build(),
        MissionBuilder {
            info: missions.missions[4].clone(),
            locations: m5::get_locations::get_locations(),
            events: m5::get_events::get_events(),
        }
        .build(),
        MissionBuilder {
            info: missions.missions[5].clone(),
            locations: m6::get_locations::get_locations(),
            events: m6::get_events::get_events(),
        }
        .build(),
    ];

    Campaign::new(adventure, info, missions)
}
