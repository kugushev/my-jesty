use crate::app::game::mission::events::events_icon::EventIcon;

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
