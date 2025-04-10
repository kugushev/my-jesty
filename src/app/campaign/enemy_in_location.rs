use crate::app::campaign::enemy_kind::EnemyKind;

#[derive(Clone)]
pub struct EnemyInLocation {
    pub kind: EnemyKind,
    pub count: i32,
}

impl EnemyInLocation {
    pub fn kind(&self) -> EnemyKind {
        self.kind
    }
    pub fn count(&self) -> i32 {
        self.count
    }
}
