use crate::app::common::position::Position;
use alloc::string::String;

pub struct Popup {
    position: Position,
    text: String,
}

impl Popup {
    pub fn new(position: Position, text: String) -> Self {
        Self { position, text }
    }

    pub fn text(&self) -> &String {
        &self.text
    }

    pub fn position(&self) -> Position {
        self.position
    }
}
