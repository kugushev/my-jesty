use crate::app::common::position::Position;
use crate::app::game::common::attack::attack_kind::AttackKind;

#[derive(Debug)]
pub enum CharacterTask {
    None,
    MoveTo {
        target: Position,
        running: bool,
    },
    Attack {
        target: Position,
        kind: AttackKind,
        cooldown: Option<f32>,
    },
}

impl CharacterTask {
    pub fn attack(
        kind: AttackKind,
        target: Position,
    ) -> Self {
        Self::Attack {
            target,
            kind,
            cooldown: None,
        }
    }
}
