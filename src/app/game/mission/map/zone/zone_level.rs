use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, Serialize, Deserialize)]
pub enum ZoneLevel {
    Home,
    Level1,
    Level2,
    Level3,
}