use crate::app::common::v_screen::SCREEN_WIDTH;

#[derive(Clone)]
pub enum SkillRadius {
    Point,
    HalfWidth,
    Width,
    // HalfZoneHeight,
    // ZoneHeight,
    // DoubleZone,
}

impl SkillRadius {
    pub fn distance(&self) -> f32 {
        match self {
            SkillRadius::Point => 0.0,
            SkillRadius::HalfWidth => SCREEN_WIDTH / 2.0,
            SkillRadius::Width => SCREEN_WIDTH,
        }
    }
}
