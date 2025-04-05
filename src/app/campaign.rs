mod campaign_info;
mod darkest_age;
mod green_invaders;
pub mod green_invaders_old;
mod homecoming;
mod mercenaries;

use crate::app::campaign::campaign_info::CampaignInfo;
use crate::app::event::Event;
use crate::app::game::mission::map::zone::zone_level::ZoneLevel;
use alloc::boxed::Box;
use alloc::ffi::{CString, NulError};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Debug;
use pd::fs::api::Cache;
use pd::fs::error::ApiError;
use pd::fs::{FileOptions, FileOptionsExt, Fs};
use pd::sys::ffi::{playdate_json, PlaydateAPI};
use pd::sys::API;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Serialize, Deserialize)]
pub struct Campaign {
    pub name: String,
    pub description: String,
    pub ending: String,
    pub missions: Vec<CampaignMission>,
    pub events: Vec<Event>,
}

impl Debug for Campaign {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Campaign {{ name: {} }}", self.name)
    }
}

impl Campaign {
    pub fn load(info: CampaignInfo) -> Option<Box<Campaign>> {
        let buf = Self::open_file(info);
        let buf = match buf {
            Ok(buf) => buf,
            Err(err) => {
                println!("Filesystem error{err}");
                return None;
            }
        };

        let json = String::from_utf8(buf);
        let json = match json {
            Ok(json) => json,
            Err(err) => {
                println!("Error from_utf8 {err}");
                return None;
            }
        };

        // unsafe {
        //     let mut pd_json = (*pd::sys::API).json;
        //     let decode = (*pd_json).decodeString.unwrap();
        //
        //     let path = CString::new(json.as_ref());
        //     let path = match path {
        //         Ok(p) => {p}
        //         Err(e) => {
        //             println!("Null error {e}");
        //             return None;
        //         }
        //     };
        //
        //     decode()
        // }
        // let parsed = JSONValue::load(&json);
        // let name = parsed.get_key_value("name");
        // match name {
        //     Ok(_) => {}
        //     Err(e) => {
        //         println!("Parsing campaign name error: {e}");
        //     }
        // }
        //
        // let events = parsed.get_key_value("events");
        // match events {
        //     Ok(e) => {
        //
        //
        //     }
        //     Err(e) => {
        //         println!("Parsing campaign name error: {e}");
        //     }
        // }

        let values= serde_json::from_str::<Value>(&json);
        match values {
            Ok(value) => {}
            Err(err) => {
                  println!("Error parsing json: {}", err);
            }
        }

        None
        // let campaign = serde_json::from_str::<Box<Campaign>>(&json);
        // match campaign {
        //     Ok(campaign) => Some(campaign),
        //     Err(err) => {
        //         println!("Error parsing json: {}", err);
        //         None
        //     }
        // }
    }

    fn open_file(info: CampaignInfo) -> Result<Vec<u8>, ApiError> {
        let fs = Fs::Cached();
        let path = info.path();
        let info = fs.metadata(&path)?;
        let mut file = fs.open(&path, FileOptions::new().read(true).read_data(true))?;

        let mut buf = vec![0_u8; info.size as usize];
        file.read(&mut buf, info.size)?;
        Ok(buf)
    }

    pub fn all_campaigns() -> Vec<CampaignInfo> {
        vec![
            CampaignInfo::DarkestAge,
            CampaignInfo::GreenInvaders,
            CampaignInfo::Homecoming,
            CampaignInfo::Mercenaries,
        ]
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct CampaignMission {
    pub name: String,
    pub briefing: String,
    pub debriefing_success: String,
    pub debriefing_failure: String,
    pub spec: CampaignMissionSpec,
}

#[derive(Serialize, Deserialize)]
pub struct CampaignMissionSpec {
    pub zones: Vec<CampaignMissionZone>,
}

impl Clone for CampaignMissionSpec {
    fn clone(&self) -> Self {
        Self {
            zones: self.zones.iter().map(|z| z.clone()).collect(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct CampaignMissionZone {
    pub level: ZoneLevel,
    pub units: i32,
}
