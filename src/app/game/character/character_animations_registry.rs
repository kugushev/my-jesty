use crate::app::game::character::character_animations::CharacterAnimationsSpritesheets;
use crate::app::game::character::character_class::CharacterClass;

#[derive(Default)]
pub struct CharacterAnimationsRegistry {
    rogue: Option<CharacterAnimationsSpritesheets>,
    warrior: Option<CharacterAnimationsSpritesheets>,
    orc: Option<CharacterAnimationsSpritesheets>,
}

impl CharacterAnimationsRegistry {
    pub(super) fn get(&mut self, class: CharacterClass) -> &mut CharacterAnimationsSpritesheets {
        let field = match class {
            CharacterClass::Rogue => &mut self.rogue,
            CharacterClass::Warrior => &mut self.warrior,
            CharacterClass::Orc => &mut self.orc,
        };

        if field.is_none() {
            let spritesheet = CharacterAnimationsSpritesheets::new(class);
            *field = Some(spritesheet);
        }

        field.as_mut().unwrap()
    }
}
