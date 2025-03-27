#[derive(Clone)]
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

#[derive(Clone)]
pub struct RollRequirements {
    pub success: i32,
    pub partial_success: i32,
}

impl RollRequirements {
    pub fn new(success: i32, partial_success: i32) -> Self {
        Self { success, partial_success }
    }
}
