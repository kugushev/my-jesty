mod green_invaders;

use crate::app::campaign::Campaign;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::fmt::Display;

#[derive(Copy, Clone)]
pub enum Adventure {
    GreenInvaders,
    // DarkestAge,
    // Homecoming,
    // Mercenaries,
}

static ADVENTURES: &[Adventure] = &[
    Adventure::GreenInvaders,
    // Adventure::DarkestAge,
    // Adventure::Homecoming,
    // Adventure::Mercenaries,
];

impl Display for Adventure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Adventure::GreenInvaders => write!(f, "Green Invaders"),
            // Adventure::DarkestAge => write!(f, "Darkest Age"),
            // Adventure::Homecoming => write!(f, "Homecoming"),
            // Adventure::Mercenaries => write!(f, "Mercenaries"),
        }
    }
}

impl Adventure {
    pub fn all() -> &'static [Adventure] {
        ADVENTURES
    }

    pub fn load(self) -> Campaign {
        match self {
            Adventure::GreenInvaders => green_invaders::create(),
        }
    }
}

fn get_root(name: &str) -> String {
    format!("assets/text/campaigns/{name}/")
}
