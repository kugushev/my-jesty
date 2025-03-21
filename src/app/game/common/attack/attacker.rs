use crate::app::common::position::Position;
use crate::app::game::common::attack::attack_kind::AttackKind;
use crate::app::game::common::attack::damage::Damage;
use crate::app::game::common::character::character_aggregator::CharacterAggregator;
use crate::app::game::common::character::character_task::CharacterTask;
use crate::utils::SimpleRand;

pub trait Attacker {
    fn attack(&mut self, target_position: Position, kind: AttackKind, random: &mut SimpleRand) -> Option<Damage>;
}

pub trait Attackable {
    fn position(&self) -> Position;
    fn suffer(&mut self, damage: Damage);
}

impl<T: CharacterAggregator> Attacker for T {
    fn attack(&mut self, target_position: Position, kind: AttackKind, random: &mut SimpleRand) -> Option<Damage> {
        let damage = self.character_mut().state_mut().issue_attack(kind, random)?;

        let attack_task = CharacterTask::attack(damage.kind(), target_position);
        self.character_mut().set_task(attack_task);

        Some(damage)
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
