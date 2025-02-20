use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::character::character_task::CharacterTask;
use crate::app::game::damage::Damage;
use crate::utils::SimpleRand;

pub struct CharacterState {
    class: CharacterClass,
    hp: i32,
    max_hp: i32,
    is_dead: bool,
}

impl CharacterState {
    pub fn new(class: CharacterClass) -> Self {
        let hitpoints = match class {
            CharacterClass::Rogue => 10,
            CharacterClass::Warrior => 20,
            CharacterClass::Orc => 5,
        };
        Self {
            class,
            hp: hitpoints,
            max_hp: hitpoints,
            is_dead: false,
        }
    }

    pub fn hp(&self) -> i32 {
        self.hp
    }
    pub fn max_hp(&self) -> i32 {
        self.max_hp
    }

    pub fn is_dead(&self) -> bool {
        self.is_dead
    }

    pub fn apply_damage(&mut self, damage: Damage) {
        self.hp -= damage.amount();
        if self.hp <= 0 {
            self.is_dead = true;
        }
    }

    pub(crate) fn get_damage(&self, random: &mut SimpleRand) -> Damage {
        let attacks = self.class.attacks();
        let rand_idx = random.next_range(0, attacks.len() as i32);
        let kind = attacks[rand_idx as usize];
        Damage::new(kind, 1)
    }
}
