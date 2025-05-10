use core::fmt::{Display, Formatter};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttackKind {
    Stab,
    Swing,
    Spell,
}

impl Display for AttackKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            AttackKind::Stab => write!(f, "Stab"),
            AttackKind::Swing => write!(f, "Swing"),
            AttackKind::Spell => write!(f, "Spell"),
        }
    }
}
