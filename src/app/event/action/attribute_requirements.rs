use alloc::format;
use alloc::string::String;
use core::fmt::{Display, Formatter};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct AttributeRequirements {
    pub str: Option<RollRequirements>,
    pub agl: Option<RollRequirements>,
    pub int: Option<RollRequirements>,
    pub sta: Option<RollRequirements>,
    pub lck: Option<RollRequirements>,
}

impl AttributeRequirements {
    pub const ZERO: AttributeRequirements = AttributeRequirements {
        str: None,
        agl: None,
        int: None,
        sta: None,
        lck: None,
    };

    pub fn also(mut self, change: impl FnOnce(&mut Self) -> ()) -> Self {
        change(&mut self);
        self
    }
}

impl Display for AttributeRequirements {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        let mut string = String::new();
        if let Some(r) = &self.str {
            string.push_str(format!(" STR:{}-{}", r.partial_success, r.success).as_str());
        }
        if let Some(r) = &self.agl {
            string.push_str(format!(" AGL:{}-{}", r.partial_success, r.success).as_str())
        }
        if let Some(r) = &self.int {
            string.push_str(format!(" INT:{}-{}", r.partial_success, r.success).as_str())
        }
        if let Some(r) = &self.sta {
            string.push_str(format!(" STA:{}-{}", r.partial_success, r.success).as_str())
        }
        if let Some(r) = &self.lck {
            string.push_str(format!(" LCK:{}-{}", r.partial_success, r.success).as_str())
        }
        write!(f, "{}", string)
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct RollRequirements {
    pub success: i32,
    pub partial_success: i32,
}

impl RollRequirements {
    pub fn new(success: i32, partial_success: i32) -> Self {
        Self {
            success,
            partial_success,
        }
    }
}
