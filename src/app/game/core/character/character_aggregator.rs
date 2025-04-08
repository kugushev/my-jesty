use crate::app::game::core::character::Character;

pub trait CharacterAggregator {
    fn character(&self) -> &Character;
    fn character_mut(&mut self) -> &mut Character;
}
