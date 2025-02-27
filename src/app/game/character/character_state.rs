use crate::app::game::attack::attack_kind::AttackKind;
use crate::app::game::attack::damage::Damage;
use crate::app::game::character::character_class::CharacterClass;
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

    pub fn get_damage(&self, kind: AttackKind) -> Damage {
        Damage::new(kind, 1)
    }

    pub fn next_attack_kind(&self, random: &mut SimpleRand) -> AttackKind {
        let attacks = self.class.attacks();
        *random.next_item(&attacks).expect("No attack kind 0_o")
    }
}
