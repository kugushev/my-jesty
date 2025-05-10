use crate::app::game::core::attack::attack_kind::AttackKind;

#[derive(Copy, Clone)]
pub struct Damage {
    kind: AttackKind,
    amount: i32,
    is_crit: bool,
}

impl Damage {
    pub fn new(kind: AttackKind, amount: i32, is_crit: bool) -> Self {
        Self {
            kind,
            amount,
            is_crit,
        }
    }

    pub fn kind(&self) -> AttackKind {
        self.kind
    }
    pub fn amount(&self) -> i32 {
        self.amount
    }
    pub fn is_crit(&self) -> bool {
        self.is_crit
    }
}
