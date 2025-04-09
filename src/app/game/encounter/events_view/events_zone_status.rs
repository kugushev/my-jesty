use crate::app::game::encounter::events_view::events_icon::EventIcon;

pub enum EventsZoneStatus {
    Hidden,
    Shown(EventIcon),
    Completed,
}

impl EventsZoneStatus {
    pub fn as_shown(&self) -> Option<&EventIcon> {
        match self {
            EventsZoneStatus::Shown(icon) => Some(icon),
            _ => None,
        }
    }
}
