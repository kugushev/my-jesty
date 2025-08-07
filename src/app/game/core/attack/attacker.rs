use crate::app::common::position::Position;
use crate::app::game::core::attack::attack_kind::AttackKind;
use crate::app::game::core::attack::damage::Damage;
use crate::app::game::core::character::character_aggregator::CharacterAggregator;
use crate::app::game::core::character::character_task::CharacterTask;
use crate::utils::SimpleRand;
use core::fmt::Display;

pub trait Attacker: Display {
    fn attack(
        &mut self,
        target_position: Position,
        kind: AttackKind,
        random: &mut SimpleRand,
    ) -> Option<Damage>;
}

pub trait Attackable: Display {
    fn position(&self) -> Position;
    fn suffer(&mut self, damage: Damage) -> i32;
}

impl<T: CharacterAggregator> Attacker for T {
    fn attack(
        &mut self,
        target_position: Position,
        kind: AttackKind,
        random: &mut SimpleRand,
    ) -> Option<Damage> {
        let character = self.character_mut();
        
        // precision check
        let precision = character.stats().borrow().precision_percent();
        let roll = random.next() % 100;
        if roll > precision { 
            // miss
            return None;
        }
        
        let damage = character
            .state_mut()
            .issue_attack(kind, random)?;
        let attack_task = CharacterTask::attack(damage.attack_kind(), target_position);
        character.set_task(attack_task);

        Some(damage)
    }
}

impl<T: CharacterAggregator> Attackable for T {
    fn position(&self) -> Position {
        self.character().position()
    }

    fn suffer(&mut self, damage: Damage) -> i32 {
        self.character_mut().state_mut().apply_damage(damage)
    }
}
