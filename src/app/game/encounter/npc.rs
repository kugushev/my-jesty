use crate::app::common::position::Position;
use crate::app::game::encounter::map::zone::Zone;

pub trait Npc {
    fn bound(&self) -> NpcBound;
}

#[derive(Copy, Clone, Debug)]
pub enum NpcBound {
    Zone(Zone),
    Position(Position),
}
