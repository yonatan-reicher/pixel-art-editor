pub use crossterm::event::KeyCode;
use std::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct KeyEvent {
    pub code: KeyCode,
    pub ctrl: bool,
}

impl KeyEvent {
    pub const fn from_code(code: KeyCode) -> Self {
        Self { code, ctrl: false }
    }

    pub const fn from_char(c: char) -> Self {
        Self::from_code(KeyCode::Char(c))
    }

    pub const fn with_ctrl(self) -> Self {
        Self { ctrl: true, ..self }
    }
}

#[derive(Debug)]
pub enum Event {
    KeyPress(KeyEvent),
    Err(io::Error),
}
