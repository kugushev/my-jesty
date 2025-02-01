use crate::app::game::character::character_animations_registry::CharacterAnimationsRegistry;
use alloc::vec::Vec;
use core::ffi::c_float;
use pd::graphics::{BitmapDrawMode, BitmapDrawModeExt};
use pd::sprite::Sprite;

#[derive(Default)]
pub struct GameContext {
    character_animations_registry: CharacterAnimationsRegistry
}

impl GameContext {
    pub fn character_animations_registry(&mut self) -> &mut CharacterAnimationsRegistry {
        &mut self.character_animations_registry
    }
}
