use crate::app::game::common::attack::attack_kind::AttackKind;

#[derive(Copy, Clone)]
pub struct Damage {
    kind: AttackKind,
    amount: i32,
}

impl Damage {
    pub fn new(kind: AttackKind, amount: i32) -> Self {
        Self { kind, amount }
    }

    pub fn kind(&self) -> AttackKind {
        self.kind
    }

    pub fn amount(&self) -> i32 {
        self.amount
    }
}
