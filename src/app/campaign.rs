pub mod adventure;
pub mod enemy_in_location;
pub mod enemy_kind;
pub mod location;
pub mod location_kind;
pub mod locations;
pub mod mission;

use crate::app::campaign::adventure::Adventure;
use crate::app::campaign::mission::{Mission, MissionId};
use crate::app::common::io::open_text_file;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};

pub struct Campaign {
    adventure: Adventure,
    first_mission_id: MissionId,
    missions: BTreeMap<MissionId, Mission>,
}

impl Campaign {
    pub fn load(adventure: Adventure) -> Option<Self> {
        let missions = Mission::load(adventure.clone())?;
        // todo: add validation

        let first_mission_id = match missions.first() {
            Some(mission) => mission.id(),
            None => {
                println!("Campaign loaded with empty missions");
                return None;
            }
        };

        println!("Fun with bTree start");
        let mut map = BTreeMap::new();
        for mission in missions.into_iter() {
            map.insert(mission.id(), mission);
        }

        println!("Fun with bTree finish");

        // Ok(Self{
        //     adventure,
        //     first_mission_id: MissionId(0)
        // })

        Some(Self {
            adventure,
            first_mission_id,
            missions: map,
        })
    }

    pub fn adventure(&self) -> Adventure {
        self.adventure
    }

    pub fn first_mission_id(&self) -> MissionId {
        self.first_mission_id
    }

    pub fn get_mission(&self, id: MissionId) -> Option<&Mission> {
        self.missions.get(&id)
    }

    pub fn load_intro(&self) -> Option<String> {
        let path = format!("{}/intro.txt", self.adventure.root());
        open_text_file(&path)
    }

    pub fn load_outro_victory(&self) -> Option<String> {
        let path = format!("{}/outro_victory.txt", self.adventure.root());
        open_text_file(&path)
    }

    pub fn load_outro_fail(&self) -> Option<String> {
        let path = format!("{}/outro_fail.txt", self.adventure.root());
        open_text_file(&path)
    }
}

// impl Campaign {
//     pub fn load(info: Campaigns) -> Option<Box<Campaign>> {
//         Self::test_event();
//
//         // let buf = Self::open_file(info);
//         // let buf = match buf {
//         //     Ok(buf) => buf,
//         //     Err(err) => {
//         //         println!("Filesystem error{err}");
//         //         return None;
//         //     }
//         // };
//         //
//         // let json = String::from_utf8(buf);
//         // let json = match json {
//         //     Ok(json) => json,
//         //     Err(err) => {
//         //         println!("Error from_utf8 {err}");
//         //         return None;
//         //     }
//         // };
//
//         // unsafe {
//         //     let mut pd_json = (*pd::sys::API).json;
//         //     let decode = (*pd_json).decodeString.unwrap();
//         //
//         //     let path = CString::new(json.as_ref());
//         //     let path = match path {
//         //         Ok(p) => {p}
//         //         Err(e) => {
//         //             println!("Null error {e}");
//         //             return None;
//         //         }
//         //     };
//         //
//         //     decode()
//         // }
//         // let parsed = JSONValue::load(&json);
//         // let name = parsed.get_key_value("name");
//         // match name {
//         //     Ok(_) => {}
//         //     Err(e) => {
//         //         println!("Parsing campaign name error: {e}");
//         //     }
//         // }
//         //
//         // let events = parsed.get_key_value("events");
//         // match events {
//         //     Ok(e) => {
//         //
//         //
//         //     }
//         //     Err(e) => {
//         //         println!("Parsing campaign name error: {e}");
//         //     }
//         // }
//
//         // let values = serde_json::from_str::<Value>(&json);
//         // match values {
//         //     Ok(value) => {}
//         //     Err(err) => {
//         //         println!("Error parsing json: {}", err);
//         //     }
//         // }
//
//         None
//         // let campaign = serde_json::from_str::<Box<Campaign>>(&json);
//         // match campaign {
//         //     Ok(campaign) => Some(campaign),
//         //     Err(err) => {
//         //         println!("Error parsing json: {}", err);
//         //         None
//         //     }
//         // }
//     }
//
//     fn test_event() {
//         let file = Self::open_test_file().expect("Open test file");
//         let json = String::from_utf8(file).expect("File to string");
//
//         let values = serde_json::from_str::<Value>(&json);
//         match values {
//             Ok(value) => {
//                 println!("{:?}", value)
//             }
//             Err(err) => {
//                 println!("Error parsing json: {}", err);
//             }
//         }
//         // let event = serde_json::from_str::<Event>(&json).expect("Parse event json");
//         // println!("{} \n {} \n Events: {}", event.caption, event.description, event.actions.len());
//     }
//
//     fn open_test_file() -> Result<Vec<u8>, ApiError> {
//         let fs = Fs::Cached();
//         let path = "assets/text/campaigns/Green_Invaders/m1/events1/event0.json";
//         let info = fs.metadata(&path)?;
//         let mut file = fs.open(&path, FileOptions::new().read(true).read_data(true))?;
//
//         let mut buf = vec![0_u8; info.size as usize];
//         file.read(&mut buf, info.size)?;
//         Ok(buf)
//     }
//
//     fn open_file(info: Campaigns) -> Result<Vec<u8>, ApiError> {
//         let fs = Fs::Cached();
//         let path = info.root();
//         let info = fs.metadata(&path)?;
//         let mut file = fs.open(&path, FileOptions::new().read(true).read_data(true))?;
//
//         let mut buf = vec![0_u8; info.size as usize];
//         file.read(&mut buf, info.size)?;
//         Ok(buf)
//     }
// }
