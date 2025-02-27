use crate::app::common::position::Position;
use crate::app::game::attack::attack_kind::AttackKind;
use crate::app::game::attack::damage::Damage;
use crate::app::game::character::character_aggregator::CharacterAggregator;
use crate::app::game::character::character_task::CharacterTask;

pub trait Attacker {
    fn attack(&mut self, target_position: Position, kind: AttackKind) -> Damage;
}

pub trait Attackable {
    fn position(&self) -> Position;
    fn suffer(&mut self, damage: Damage);
}

impl<T: CharacterAggregator> Attacker for T {
    fn attack(&mut self, target_position: Position, kind: AttackKind) -> Damage {
        let damage = self.character().state().get_damage(kind);

        let attack_task = CharacterTask::attack(damage.kind(), target_position);
        self.character_mut().set_task(attack_task);

        damage
    }
}

impl<T: CharacterAggregator> Attackable for T {
    fn position(&self) -> Position {
        self.character().position()
    }

    fn suffer(&mut self, damage: Damage) {
        self.character_mut().state_mut().apply_damage(damage);
    }
}
