use crate::app::event::events::event0::event0;
use crate::app::event::events::event1::event1;
use crate::app::event::events::event2::event2;
use crate::app::event::events::event3::event3;
use crate::app::event::events::event4::event4;
use crate::app::event::events::event5::event5;
use crate::app::event::events::event6::event6;
use crate::app::event::events::event7::event7;
use crate::app::event::events::event8::event8;
use crate::app::event::Event;
use alloc::vec;
use alloc::vec::Vec;

mod event0;
mod event1;
mod event2;
mod event3;
mod event4;
mod event5;
mod event6;
mod event7;
mod event8;

pub fn all_events() -> Vec<Event> {
    vec![
        event0(),
        event1(),
        event2(),
        event3(),
        event4(),
        event5(),
        event6(),
        event7(),
        event8(),
    ]
}


pub struct Events {
    pub events: Vec<Event>,
}