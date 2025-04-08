use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::fmt::Display;

#[derive(Copy, Clone)]
pub enum Adventure {
    GreenInvaders,
    DarkestAge,
    Homecoming,
    Mercenaries,
}

static ADVENTURES: &[Adventure] = &[
    Adventure::GreenInvaders,
    Adventure::DarkestAge,
    Adventure::Homecoming,
    Adventure::Mercenaries,
];

impl Display for Adventure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Adventure::GreenInvaders => write!(f, "Green Invaders"),
            Adventure::DarkestAge => write!(f, "Darkest Age"),
            Adventure::Homecoming => write!(f, "Homecoming"),
            Adventure::Mercenaries => write!(f, "Mercenaries"),
        }
    }
}

impl Adventure {
    pub fn all() -> &'static [Adventure] {
        ADVENTURES
    }

    pub fn root(&self) -> String {
        match self {
            Adventure::GreenInvaders => get_root("Green_Invaders"),
            Adventure::DarkestAge => get_root("Darkest_Age"),
            Adventure::Homecoming => get_root("Homecoming"),
            Adventure::Mercenaries => get_root("Mercenaries"),
        }
    }
}

fn get_root(name: &str) -> String {
    format!("assets/text/campaigns/{name}/")
}
