use crate::app::game::core::character::character_animations_registry::CharacterAnimationsRegistry;
use crate::app::game::core::character::character_view::character_hp_bar::CharacterHpBar;
use alloc::boxed::Box;
use pd::graphics::bitmap::Bitmap;

pub struct CharacterViewRegistry {
    animations_registry: Box<CharacterAnimationsRegistry>,
    hp_bar: Bitmap,
}

impl Default for CharacterViewRegistry {
    fn default() -> Self {
        Self {
            animations_registry: Box::new(Default::default()),
            hp_bar: CharacterHpBar::bitmap(),
        }
    }
}

impl CharacterViewRegistry {
    pub fn animations_registry(&mut self) -> &mut CharacterAnimationsRegistry {
        &mut self.animations_registry
    }

    pub fn hp_bar_bitmap(&self) -> &Bitmap {
        &self.hp_bar
    }
}
