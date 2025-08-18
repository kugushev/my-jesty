use crate::app::game::core::character::character_animations::CharacterAnimationsSpritesheets;
use crate::app::game::core::character::character_class::CharacterClass;

#[derive(Default)]
pub struct CharacterAnimationsRegistry {
    // heroes
    barbarian: Option<CharacterAnimationsSpritesheets>,
    rogue: Option<CharacterAnimationsSpritesheets>,
    mage: Option<CharacterAnimationsSpritesheets>,
    warrior: Option<CharacterAnimationsSpritesheets>,
    priest: Option<CharacterAnimationsSpritesheets>,
    ranger: Option<CharacterAnimationsSpritesheets>,
    monk: Option<CharacterAnimationsSpritesheets>,

    // enemies
    orc: Option<CharacterAnimationsSpritesheets>,
    goblin: Option<CharacterAnimationsSpritesheets>,
    dark_knight: Option<CharacterAnimationsSpritesheets>,
}

impl CharacterAnimationsRegistry {
    pub(in crate::app::game) fn get(
        &mut self,
        class: CharacterClass,
    ) -> &mut CharacterAnimationsSpritesheets {
        let field = match class {
            // heroes
            CharacterClass::Barbarian => &mut self.barbarian,
            CharacterClass::Rogue => &mut self.rogue,
            CharacterClass::Witch => &mut self.mage,
            CharacterClass::Warrior => &mut self.warrior,
            CharacterClass::Priest => &mut self.priest,
            CharacterClass::Ranger => &mut self.ranger,
            CharacterClass::Monk => &mut self.monk,
            // enemies
            CharacterClass::Orc => &mut self.orc,
            CharacterClass::Goblin => &mut self.goblin,
            CharacterClass::DarkKnight => &mut self.dark_knight,
        };

        if field.is_none() {
            let spritesheet = CharacterAnimationsSpritesheets::new(class);
            *field = Some(spritesheet);
        }

        field.as_mut().unwrap()
    }
}
