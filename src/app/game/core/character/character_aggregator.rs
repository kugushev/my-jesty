use core::fmt::Display;
use crate::app::game::core::character::Character;

pub trait CharacterAggregator: Display {
    fn character(&self) -> &Character;
    fn character_mut(&mut self) -> &mut Character;
}
