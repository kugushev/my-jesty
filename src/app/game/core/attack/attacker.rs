use crate::app::common::position::Position;
use crate::app::game::core::attack::attack_kind::AttackKind;
use crate::app::game::core::attack::damage::Damage;
use crate::app::game::core::character::character_aggregator::CharacterAggregator;
use crate::app::game::core::character::character_attribute::CharacterAttribute;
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
    fn evasion(&self) -> i32;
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
        let damage = character.state_mut().issue_attack(kind, random)?;
        let attack_task = CharacterTask::attack(damage.attack_kind(), target_position);
        character.set_task(attack_task);

        Some(damage)
    }
}

fn hit_check(accuracy: i32, evasion: i32, random: &mut SimpleRand) -> bool {
    let mut delta = accuracy - evasion;

    let mut success;
    loop {
        success = random.toss_coin();

        match (delta, success) {
            (0, _) => return success,
            (1.., true) => return true,
            (1.., false) => delta -= 1,
            (..0, false) => return false,
            (..0, true) => delta += 1,
        }
    }
}

impl<T: CharacterAggregator> Attackable for T {
    fn position(&self) -> Position {
        self.character().position()
    }

    fn evasion(&self) -> i32 {
        self.character()
            .stats()
            .borrow()
            .get_attribute(CharacterAttribute::EVS)
    }

    fn suffer(&mut self, damage: Damage) -> i32 {
        self.character_mut().state_mut().apply_damage(damage)
    }
}
