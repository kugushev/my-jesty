use crate::app::common::position::Position;

#[derive(Debug)]
pub enum CharacterTask {
    None,
    MoveTo {
        target: Position,
        running: bool,
    },
    Attack {
        target: Position,
        cooldown: Option<f32>
    },
}

impl CharacterTask {
    pub fn attack(target: Position) -> Self {
        Self::Attack {
            target,
            cooldown: None
        }
    }
}
