use serde::Deserialize;

#[derive(Copy, Clone, Deserialize)]
pub enum EnemyKind {
    Orc,
    Goblin,
    DarkKnight,
}