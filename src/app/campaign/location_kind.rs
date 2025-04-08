use serde::Deserialize;

#[derive(Copy, Clone, Deserialize)]
pub enum LocationKind {
    Home,
    Hostile,
}