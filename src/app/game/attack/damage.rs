use crate::app::game::attack::attack_kind::AttackKind;

#[derive(Copy, Clone)]
pub struct Damage {
    kind: AttackKind,
    amount: f32,
}

impl Damage {
    pub fn new(kind: AttackKind, amount: f32) -> Self {
        Self { kind, amount }
    }

    pub fn kind(&self) -> AttackKind {
        self.kind
    }

    pub fn amount(&self) -> f32 {
        self.amount
    }
}
