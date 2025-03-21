use crate::app::game::common::character::Character;

pub trait CharacterAggregator {
    fn character(&self) -> &Character;
    fn character_mut(&mut self) -> &mut Character;
}
