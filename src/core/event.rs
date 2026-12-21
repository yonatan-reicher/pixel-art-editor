use std::io;
use crossterm::event::KeyCode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyEvent {
    pub code: KeyCode,
    pub ctrl: bool,
}

#[derive(Debug)]
pub enum Event {
    KeyPress(KeyEvent),
    Err(io::Error),
}
