use crate::app::game::common::character::character_animations::CharacterAnimationsSpritesheets;
use crate::app::game::common::character::character_class::CharacterClass;

#[derive(Default)]
pub struct CharacterAnimationsRegistry {
    rogue: Option<CharacterAnimationsSpritesheets>,
    warrior: Option<CharacterAnimationsSpritesheets>,
    mage: Option<CharacterAnimationsSpritesheets>,
    militia: Option<CharacterAnimationsSpritesheets>,

    // enemies
    orc: Option<CharacterAnimationsSpritesheets>,
    goblin: Option<CharacterAnimationsSpritesheets>,
    dark_knight: Option<CharacterAnimationsSpritesheets>,
}

impl CharacterAnimationsRegistry {
    pub(in crate::app::game) fn get(&mut self, class: CharacterClass) -> &mut CharacterAnimationsSpritesheets {
        let field = match class {
            CharacterClass::Rogue => &mut self.rogue,
            CharacterClass::Warrior => &mut self.warrior,
            CharacterClass::Mage => &mut self.mage,
            CharacterClass::Militia => &mut self.militia,

            // enemies
            CharacterClass::Orc => &mut self.orc,
            CharacterClass::Goblin => &mut self.goblin,
            CharacterClass::DarkKnight => &mut self.dark_knight
        };

        if field.is_none() {
            let spritesheet = CharacterAnimationsSpritesheets::new(class);
            *field = Some(spritesheet);
        }

        field.as_mut().unwrap()
    }
}
