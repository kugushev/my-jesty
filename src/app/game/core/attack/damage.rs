use crate::app::game::core::attack::attack_kind::AttackKind;

#[derive(Copy, Clone)]
pub struct Damage {
    attack_kind: AttackKind,
    amount: i32,
    damage_kind: DamageKind,
}

#[derive(Copy, Clone)]
pub enum DamageKind {
    Regular,
    Critical,
    Unluck
}

impl Damage {
    pub fn new(attack_kind: AttackKind, amount: i32, damage_kind: DamageKind) -> Self {
        Self {
            attack_kind,
            amount,
            damage_kind,
        }
    }

    pub fn attack_kind(&self) -> AttackKind {
        self.attack_kind
    }
    pub fn amount(&self) -> i32 {
        self.amount
    }
    pub fn damage_kind(&self) -> DamageKind {
        self.damage_kind
    }
}
