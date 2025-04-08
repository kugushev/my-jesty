use crate::app::campaign::enemy_kind::EnemyKind;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct EnemyInLocation {
    kind: EnemyKind,
    count: i32,
}

impl EnemyInLocation {
    pub fn kind(&self) -> EnemyKind {
        self.kind
    }
    pub fn count(&self) -> i32 {
        self.count
    }
}
