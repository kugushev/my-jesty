use crate::app::game::common::character::character_animations_registry::CharacterAnimationsRegistry;
use pd::graphics::bitmap::{Bitmap, Color};
use crate::app::game::common::character::character_view::character_hp_bar::CharacterHpBar;

pub struct CharacterViewRegistry {
    animations_registry: CharacterAnimationsRegistry,
    hp_bar: Bitmap,
}

impl Default for CharacterViewRegistry {
    fn default() -> Self {
        Self {
            animations_registry: Default::default(),
            hp_bar: CharacterHpBar::bitmap()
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
